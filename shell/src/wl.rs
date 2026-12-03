//! Wayland compositor for outside apps (the browser, later Android through
//! Waydroid). The protocol side runs on its own thread; the shell draws the
//! windows: every new frame of an app is put together here (surface, its
//! subsurfaces and popups) into one RGBA picture and handed to the UI thread,
//! which shows it in the app window like a system app. Touch and keys from
//! the shell come back here and go to the app.
//!
//! Buffers are shared memory (wl_shm): the apps draw on the CPU (GTK with the
//! cairo renderer, Firefox with software WebRender). GPU buffers (dmabuf) are a
//! later step.

use std::collections::HashMap;
use std::os::unix::io::OwnedFd;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use smithay::backend::allocator::{dmabuf::Dmabuf, Buffer, Format, Fourcc, Modifier};
use smithay::delegate_compositor;
use smithay::delegate_dmabuf;
use smithay::delegate_text_input_manager;
use smithay::wayland::text_input::{TextInputHandle, TextInputManagerState};
use smithay::delegate_data_device;
use smithay::delegate_output;
use smithay::delegate_seat;
use smithay::delegate_shm;
use smithay::delegate_xdg_shell;
use smithay::delegate_viewporter;
use smithay::wayland::viewporter::{ViewportCachedState, ViewporterState};
use smithay::input::keyboard::{FilterResult, XkbConfig};
use smithay::input::touch::{DownEvent, MotionEvent, UpEvent};
use smithay::input::{Seat, SeatHandler, SeatState};
use smithay::output::{Mode, Output, PhysicalProperties, Scale, Subpixel};
use smithay::reexports::calloop::{channel, generic::Generic, EventLoop, Interest, PostAction};
use smithay::reexports::wayland_protocols::xdg::shell::server::xdg_toplevel;
use smithay::reexports::wayland_server::backend::{ClientData, ClientId, DisconnectReason};
use smithay::reexports::wayland_server::protocol::{wl_buffer, wl_seat, wl_shm, wl_surface::WlSurface};
use smithay::reexports::wayland_server::{Client, Display, Resource};
use smithay::utils::{Logical, Point, Serial, Transform, SERIAL_COUNTER};
use smithay::wayland::buffer::BufferHandler;
use smithay::wayland::dmabuf::{get_dmabuf, DmabufGlobal, DmabufHandler, DmabufState, ImportNotifier};
use smithay::wayland::compositor::{
    get_parent, with_states, with_surface_tree_downward, BufferAssignment, CompositorClientState,
    CompositorHandler, CompositorState, SubsurfaceCachedState, SurfaceAttributes, TraversalAction,
};
use smithay::wayland::output::{OutputHandler, OutputManagerState};
use smithay::wayland::selection::data_device::{
    ClientDndGrabHandler, DataDeviceHandler, DataDeviceState, ServerDndGrabHandler,
};
use smithay::wayland::selection::SelectionHandler;
use smithay::wayland::shell::xdg::{
    PopupSurface, PositionerState, ToplevelSurface, XdgShellHandler, XdgShellState, XdgToplevelSurfaceData,
};
use smithay::wayland::shm::{with_buffer_contents, ShmHandler, ShmState};
use smithay::wayland::socket::ListeningSocketSource;

/// The shell imports app buffers as GPU textures (set by ToWl::Gpu)
static GPU: AtomicBool = AtomicBool::new(false);

/// Logical size of the screen (the shell's 360x640 points at scale 2)
pub const SCALE: i32 = 2;

/// One surface of a window on the GPU path, in window points
pub struct Layer {
    /// the surface, stable while it lives (to keep its texture)
    pub key: u64,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub content: LayerContent,
}

pub enum LayerContent {
    /// same picture as in the last scene
    Keep,
    /// a new GPU buffer: make it a texture, give `token` back once replaced
    Dma { w: i32, h: i32, fourcc: u32, modifier: u64, fd: std::os::fd::OwnedFd, offset: u32, stride: u32, token: u64 },
    /// shared memory pixels (RGBA, premultiplied), already in the buffer
    /// the shell's image uses: one copy per frame instead of two
    Rgba { buf: slint::SharedPixelBuffer<slint::Rgba8Pixel> },
}

/// From the compositor to the shell
pub enum ToUi {
    /// The window as layers (surface, subsurfaces, popups): GPU buffers are
    /// shown without a copy. Firefox draws the page in a subsurface
    Scene { id: u32, layers: Vec<Layer> },
    /// A new window (an app's main window)
    Opened { id: u32, app_id: String, title: String },
    Title { id: u32, title: String },
    /// A new picture of the window: RGBA, premultiplied, w x h pixels
    Frame { id: u32, w: u32, h: u32, rgba: Vec<u8> },
    Closed { id: u32 },
    /// The app wants text (a field got focus) or not any more
    Keyboard(bool),
    /// A new GPU frame of the window, shown without a copy: the shell makes
    /// it a texture. Give `token` back (ToWl::Release) once it is replaced
    Dma { id: u32, w: i32, h: i32, fourcc: u32, modifier: u64, fd: std::os::fd::OwnedFd, offset: u32, stride: u32, token: u64 },
}

/// From the shell to the compositor
pub enum ToWl {
    /// Touch in window points (logical): 0 down, 1 move, 2 up
    Touch { id: u32, kind: u8, slot: i32, x: f64, y: f64 },
    /// Text typed on the shell keyboard
    Text(String),
    /// A key by evdev code (backspace, enter, arrows, KEY_BACK for Android)
    Key(u32),
    /// Keys held, then a key (Alt+Left: back in a browser)
    Chord(Vec<u32>, u32),
    /// Window size in points (the space under the status bar)
    Size { w: i32, h: i32 },
    /// Ask the app to close the window
    Close { id: u32 },
    /// The shell shows this window (frames are made only for it)
    Show(Option<u32>),
    /// The shell's GPU can take app buffers as textures (true) or not
    Gpu(bool),
    /// A GPU frame is no longer on screen: its buffer goes back to the app
    Release(u64),
}

pub struct Handle {
    pub tx: channel::Sender<ToWl>,
    /// The UI took the last frame: the compositor may make the next one
    pub taken: Arc<AtomicBool>,
    pub socket: String,
}

/// The surface's current GPU buffer, kept (not released) while on screen
struct SurfaceDma {
    buf: wl_buffer::WlBuffer,
    dma: Dmabuf,
    fresh: bool,
    scale: i32,
}

#[derive(Default)]
struct SurfacePixels {
    w: i32,
    h: i32,
    scale: i32,
    /// new content counter, and the one last sent in a scene
    version: u64,
    sent: u64,
    /// RGBA premultiplied
    rgba: Vec<u8>,
}

struct Win {
    id: u32,
    top: ToplevelSurface,
    title: String,
    dirty: bool,
}

struct State {
    compositor: CompositorState,
    xdg: XdgShellState,
    shm: ShmState,
    seat_state: SeatState<State>,
    data_device: DataDeviceState,
    _outputs: OutputManagerState,
    dmabuf: DmabufState,
    _dmabuf_global: Option<DmabufGlobal>,
    output: Output,
    seat: Seat<State>,
    wins: Vec<Win>,
    popups: Vec<(PopupSurface, u32)>,
    next_id: u32,
    shown: Option<u32>,
    size: (i32, i32),
    ui: Box<dyn Fn(ToUi) + Send>,
    taken: Arc<AtomicBool>,
    start: Instant,
    touch_focus: HashMap<i32, (WlSurface, Point<f64, Logical>)>,
    /// textures from app buffers in the shell (zero copy)
    gpu: bool,
    held: HashMap<u64, wl_buffer::WlBuffer>,
    next_token: u64,
    _text_input: TextInputManagerState,
    _viewporter: ViewporterState,
    /// text-input: instances told about the focus, keyboard asked for
    ti_seen: usize,
    ti_focus: Option<WlSurface>,
    kb_wanted: bool,
}

#[derive(Default)]
struct ClientState {
    compositor_state: CompositorClientState,
}
impl ClientData for ClientState {
    fn initialized(&self, _: ClientId) {}
    fn disconnected(&self, _: ClientId, _: DisconnectReason) {}
}

impl BufferHandler for State {
    fn buffer_destroyed(&mut self, _: &wl_buffer::WlBuffer) {}
}

impl CompositorHandler for State {
    fn compositor_state(&mut self) -> &mut CompositorState {
        &mut self.compositor
    }
    fn client_compositor_state<'a>(&self, client: &'a Client) -> &'a CompositorClientState {
        &client.get_data::<ClientState>().unwrap().compositor_state
    }
    fn commit(&mut self, surface: &WlSurface) {
        // Copy the new buffer out of the client's memory at once and give it
        // back: the app can draw the next frame into it meanwhile
        with_states(surface, |states| {
            let mut guard = states.cached_state.get::<SurfaceAttributes>();
            let attrs = guard.current();
            let scale = attrs.buffer_scale.max(1);
            if let Some(BufferAssignment::NewBuffer(buf)) = attrs.buffer.take() {
                let px = states.data_map.get_or_insert_threadsafe(|| Mutex::new(SurfacePixels::default()));
                let mut px = px.lock().unwrap();
                if let Ok(dma) = get_dmabuf(&buf) {
                    if GPU.load(Ordering::Relaxed) {
                        // zero copy: the shell samples the buffer itself
                        let slot = states.data_map.get_or_insert_threadsafe(|| Mutex::new(None::<SurfaceDma>));
                        let mut slot = slot.lock().unwrap();
                        if let Some(old) = slot.take() {
                            if old.fresh {
                                old.buf.release();
                            }
                        }
                        *slot = Some(SurfaceDma { buf: buf.clone(), dma: dma.clone(), fresh: true, scale });
                        px.w = 0;
                        return;
                    }
                    copy_dmabuf(dma, &mut px, scale);
                }
                if let Some(slot) = states.data_map.get::<Mutex<Option<SurfaceDma>>>() {
                    if let Some(old) = slot.lock().unwrap().take() {
                        if old.fresh {
                            old.buf.release();
                        }
                    }
                }
                let _ = with_buffer_contents(&buf, |ptr, len, d| {
                    let (w, h, stride, off) = (d.width, d.height, d.stride, d.offset);
                    if w <= 0 || h <= 0 || (off + stride * h) as usize > len {
                        return;
                    }
                    let opaque = d.format == wl_shm::Format::Xrgb8888;
                    let src = unsafe { std::slice::from_raw_parts(ptr.add(off as usize), (stride * h) as usize) };
                    px.rgba.resize((w * h * 4) as usize, 0);
                    // ARGB8888 little endian = B G R A in memory: swap R and B
                    // a whole pixel at a time (one u32: the compiler turns
                    // the loop into NEON on the phone, 4 pixels per step)
                    let amask: u32 = if opaque { 0xff00_0000 } else { 0 };
                    for y in 0..h as usize {
                        let s = &src[y * stride as usize..y * stride as usize + w as usize * 4];
                        let o = &mut px.rgba[y * w as usize * 4..(y + 1) * w as usize * 4];
                        for (sp, op) in s.chunks_exact(4).zip(o.chunks_exact_mut(4)) {
                            let v = u32::from_le_bytes([sp[0], sp[1], sp[2], sp[3]]);
                            let r = (v & 0xff00_ff00) | ((v >> 16) & 0xff) | ((v & 0xff) << 16) | amask;
                            op.copy_from_slice(&r.to_le_bytes());
                        }
                    }
                    px.w = w;
                    px.h = h;
                    px.scale = scale;
                    px.version += 1;
                });
                buf.release();
            } else if let Some(BufferAssignment::Removed) = attrs.buffer.take() {
                if let Some(px) = states.data_map.get::<Mutex<SurfacePixels>>() {
                    let mut px = px.lock().unwrap();
                    px.w = 0;
                    px.h = 0;
                }
            }
        });
        // Mark the window this surface belongs to
        let mut root = surface.clone();
        while let Some(p) = get_parent(&root) {
            root = p;
        }
        let popup_parent = self.popups.iter().find(|(p, _)| p.wl_surface() == &root).map(|(_, id)| *id);
        for w in self.wins.iter_mut() {
            if w.top.wl_surface() == &root || popup_parent == Some(w.id) {
                w.dirty = true;
                self.output.enter(&root);
            }
        }
        // Title changes come with commits
        let mut changed = Vec::new();
        for w in self.wins.iter_mut() {
            let t = with_states(w.top.wl_surface(), |s| {
                s.data_map.get::<XdgToplevelSurfaceData>().and_then(|d| d.lock().ok().and_then(|d| d.title.clone()))
            })
            .unwrap_or_default();
            if t != w.title {
                w.title = t.clone();
                changed.push((w.id, t));
            }
        }
        for (id, title) in changed {
            (self.ui)(ToUi::Title { id, title });
        }
    }
}

impl XdgShellHandler for State {
    fn xdg_shell_state(&mut self) -> &mut XdgShellState {
        &mut self.xdg
    }
    fn new_toplevel(&mut self, surface: ToplevelSurface) {
        // Phone windows: always the whole app area, no decorations
        let (w, h) = self.size;
        surface.with_pending_state(|s| {
            s.states.set(xdg_toplevel::State::Activated);
            s.states.set(xdg_toplevel::State::Maximized);
            s.size = Some((w, h).into());
        });
        surface.send_configure();
        self.next_id += 1;
        let id = self.next_id;
        let app_id = with_states(surface.wl_surface(), |s| {
            s.data_map.get::<XdgToplevelSurfaceData>().and_then(|d| d.lock().ok().and_then(|d| d.app_id.clone()))
        })
        .unwrap_or_default();
        self.output.enter(surface.wl_surface());
        if let Some(k) = self.seat.get_keyboard() {
            k.set_focus(self, Some(surface.wl_surface().clone()), SERIAL_COUNTER.next_serial());
        }
        self.wins.push(Win { id, top: surface, title: String::new(), dirty: true });
        (self.ui)(ToUi::Opened { id, app_id, title: String::new() });
    }
    fn toplevel_destroyed(&mut self, surface: ToplevelSurface) {
        if let Some(i) = self.wins.iter().position(|w| w.top == surface) {
            let id = self.wins.remove(i).id;
            (self.ui)(ToUi::Closed { id });
        }
    }
    fn new_popup(&mut self, surface: PopupSurface, positioner: PositionerState) {
        surface.with_pending_state(|s| s.geometry = positioner.get_geometry());
        let _ = surface.send_configure();
        // the popup belongs to the window its parent surface is part of
        let mut parent = surface.get_parent_surface();
        let mut id = None;
        while let Some(p) = parent {
            if let Some(w) = self.wins.iter().find(|w| w.top.wl_surface() == &p) {
                id = Some(w.id);
                break;
            }
            if let Some((pp, pid)) = self.popups.iter().find(|(pp, _)| pp.wl_surface() == &p) {
                let _ = pp;
                id = Some(*pid);
                break;
            }
            parent = get_parent(&p);
        }
        if let Some(id) = id {
            self.popups.push((surface, id));
        }
    }
    fn popup_destroyed(&mut self, surface: PopupSurface) {
        if let Some(i) = self.popups.iter().position(|(p, _)| *p == surface) {
            let (_, id) = self.popups.remove(i);
            if let Some(w) = self.wins.iter_mut().find(|w| w.id == id) {
                w.dirty = true;
            }
        }
    }
    fn grab(&mut self, _: PopupSurface, _: wl_seat::WlSeat, _: Serial) {}
    fn reposition_request(&mut self, surface: PopupSurface, positioner: PositionerState, token: u32) {
        surface.with_pending_state(|s| s.geometry = positioner.get_geometry());
        surface.send_repositioned(token);
    }
}

impl ShmHandler for State {
    fn shm_state(&self) -> &ShmState {
        &self.shm
    }
}

impl SeatHandler for State {
    type KeyboardFocus = WlSurface;
    type PointerFocus = WlSurface;
    type TouchFocus = WlSurface;
    fn seat_state(&mut self) -> &mut SeatState<Self> {
        &mut self.seat_state
    }
}

impl SelectionHandler for State {
    type SelectionUserData = ();
}
impl DataDeviceHandler for State {
    fn data_device_state(&self) -> &DataDeviceState {
        &self.data_device
    }
}
impl ClientDndGrabHandler for State {}
impl ServerDndGrabHandler for State {
    fn send(&mut self, _: String, _: OwnedFd, _: Seat<Self>) {}
}
impl OutputHandler for State {}

impl DmabufHandler for State {
    fn dmabuf_state(&mut self) -> &mut DmabufState {
        &mut self.dmabuf
    }
    fn dmabuf_imported(&mut self, _: &DmabufGlobal, dmabuf: Dmabuf, notifier: ImportNotifier) {
        // only single plane linear buffers: those the CPU can read
        if dmabuf.num_planes() == 1 && (dmabuf.format().modifier == Modifier::Linear || GPU.load(Ordering::Relaxed)) {
            let _ = notifier.successful::<State>();
        } else {
            notifier.failed();
        }
    }
}

/// GPU buffers in linear layout (the only ones offered): map and copy
fn copy_dmabuf(d: &Dmabuf, px: &mut SurfacePixels, scale: i32) {
    use std::os::fd::AsRawFd;
    let size = d.size();
    let (w, h) = (size.w, size.h);
    let fmt = d.format().code;
    let Some(fd) = d.handles().next() else { return };
    let off = d.offsets().next().unwrap_or(0) as usize;
    let stride = d.strides().next().unwrap_or(0) as usize;
    if w <= 0 || h <= 0 || stride < w as usize * 4 {
        return;
    }
    let len = off + stride * h as usize;
    // DMA_BUF_IOCTL_SYNC: start/end of a CPU read
    #[repr(C)]
    struct Sync { flags: u64 }
    const SYNC: u64 = 0x40086200; // _IOW('b', 0, u64)
    let raw = fd.as_raw_fd();
    unsafe {
        let p = libc::mmap(std::ptr::null_mut(), len, libc::PROT_READ, libc::MAP_SHARED, raw, 0);
        if p == libc::MAP_FAILED {
            return;
        }
        let s = Sync { flags: 1 | 0 }; // READ | START
        libc::ioctl(raw, SYNC as _, &s);
        let src = std::slice::from_raw_parts((p as *const u8).add(off), stride * h as usize);
        px.rgba.resize((w * h * 4) as usize, 0);
        let opaque = matches!(fmt, Fourcc::Xrgb8888 | Fourcc::Xbgr8888);
        let bgr = matches!(fmt, Fourcc::Argb8888 | Fourcc::Xrgb8888);
        for y in 0..h as usize {
            let srow = &src[y * stride..y * stride + w as usize * 4];
            let orow = &mut px.rgba[y * w as usize * 4..(y + 1) * w as usize * 4];
            for (sp, op) in srow.chunks_exact(4).zip(orow.chunks_exact_mut(4)) {
                if bgr {
                    op[0] = sp[2];
                    op[1] = sp[1];
                    op[2] = sp[0];
                } else {
                    op[0] = sp[0];
                    op[1] = sp[1];
                    op[2] = sp[2];
                }
                op[3] = if opaque { 255 } else { sp[3] };
            }
        }
        let e = Sync { flags: 1 | 4 }; // READ | END
        libc::ioctl(raw, SYNC as _, &e);
        libc::munmap(p, len);
    }
    px.w = w;
    px.h = h;
    px.scale = scale;
}

delegate_compositor!(State);
delegate_xdg_shell!(State);
delegate_shm!(State);
delegate_seat!(State);
delegate_data_device!(State);
delegate_output!(State);
delegate_dmabuf!(State);
delegate_text_input_manager!(State);
// Firefox draws the page in a subsurface whose buffer is in screen pixels
// and sets its size in points with wp_viewport. Without the protocol the
// page came out twice as big and covered the toolbar (Firefox on 0.4.96)
delegate_viewporter!(State);

/// Window geometry offset (client side shadows): where the window starts in its surface
fn geometry_offset(top: &ToplevelSurface) -> Point<i32, Logical> {
    with_states(top.wl_surface(), |s| {
        s.cached_state
            .get::<smithay::wayland::shell::xdg::SurfaceCachedState>()
            .current()
            .geometry
            .map(|g| g.loc)
            .unwrap_or_default()
    })
}

/// Size of a surface on screen, in points: the wp_viewport destination when
/// the client set one, otherwise the buffer divided by its scale
fn surface_points(states: &smithay::wayland::compositor::SurfaceData, w: i32, h: i32, scale: i32) -> (f32, f32) {
    if let Some(d) = states.cached_state.get::<ViewportCachedState>().current().dst {
        return (d.w as f32, d.h as f32);
    }
    let sc = scale.max(1) as f32;
    (w as f32 / sc, h as f32 / sc)
}

/// CHEIP_WL_DEBUG: every surface of a window, where and how big
fn debug_tree(surface: &WlSurface, off: Point<i32, Logical>) {
    let mut lines = Vec::new();
    with_surface_tree_downward(
        surface,
        Point::<i32, Logical>::from((-off.x, -off.y)),
        |_, states, loc| {
            let mut loc = *loc;
            if states.role == Some("subsurface") {
                loc += states.cached_state.get::<SubsurfaceCachedState>().current().location;
            }
            TraversalAction::DoChildren(loc)
        },
        |_, states, loc| {
            let mut loc = *loc;
            if states.role == Some("subsurface") {
                loc += states.cached_state.get::<SubsurfaceCachedState>().current().location;
            }
            let (w, h, sc) = states
                .data_map
                .get::<Mutex<SurfacePixels>>()
                .map(|p| {
                    let p = p.lock().unwrap();
                    (p.w, p.h, p.scale)
                })
                .unwrap_or((0, 0, 0));
            let (pw, ph) = surface_points(states, w, h, sc);
            lines.push(format!("{:?} at {},{} buffer {}x{} scale {} -> {}x{} pt", states.role, loc.x, loc.y, w, h, sc, pw, ph));
        },
        |_, _, _| true,
    );
    eprintln!("wl tree (offset {},{}): {}", off.x, off.y, lines.join(" | "));
}

/// Draw a surface tree into `out` (RGBA, ow x oh pixels) at `at` (points)
fn paint_tree(surface: &WlSurface, at: Point<i32, Logical>, out: &mut [u8], ow: i32, oh: i32) {
    with_surface_tree_downward(
        surface,
        at,
        |_, states, loc| {
            let mut loc = *loc;
            if states.role == Some("subsurface") {
                let mut g = states.cached_state.get::<SubsurfaceCachedState>();
                loc += g.current().location;
            }
            TraversalAction::DoChildren(loc)
        },
        |_, states, loc| {
            let mut loc = *loc;
            if states.role == Some("subsurface") {
                let mut g = states.cached_state.get::<SubsurfaceCachedState>();
                loc += g.current().location;
            }
            let Some(px) = states.data_map.get::<Mutex<SurfacePixels>>() else { return };
            let px = px.lock().unwrap();
            if px.w == 0 {
                return;
            }
            // Buffer pixels to screen pixels: the screen is SCALE pixels per
            // point; the size in points comes from the viewport or the scale
            let (pw, ph) = surface_points(states, px.w, px.h, px.scale);
            let (dx, dy) = (loc.x * SCALE, loc.y * SCALE);
            let dw = (pw * SCALE as f32) as i32;
            let dh = (ph * SCALE as f32) as i32;
            let (kx, ky) = (dw.max(1) as f32 / px.w as f32, dh.max(1) as f32 / px.h as f32);
            // One buffer pixel per screen pixel (a browser at scale 2, or with
            // a viewport): whole rows at once, no per-pixel scaling maths
            if dw == px.w && dh == px.h {
                let x0 = (-dx).max(0);
                let x1 = (ow - dx).min(dw);
                if x1 <= x0 {
                    return;
                }
                for y in 0..dh {
                    let oy = dy + y;
                    if oy < 0 || oy >= oh {
                        continue;
                    }
                    let src = &px.rgba[((y * px.w + x0) * 4) as usize..((y * px.w + x1) * 4) as usize];
                    let dst = &mut out[((oy * ow + dx + x0) * 4) as usize..((oy * ow + dx + x1) * 4) as usize];
                    for (d, s) in dst.chunks_exact_mut(4).zip(src.chunks_exact(4)) {
                        let a = s[3] as u32;
                        if a == 255 {
                            d.copy_from_slice(s);
                        } else if a > 0 {
                            for c in 0..4 {
                                d[c] = (s[c] as u32 + d[c] as u32 * (255 - a) / 255) as u8;
                            }
                        }
                    }
                }
                return;
            }
            for y in 0..dh {
                let oy = dy + y;
                if oy < 0 || oy >= oh {
                    continue;
                }
                let sy = ((y as f32 / ky) as i32).min(px.h - 1);
                for x in 0..dw {
                    let ox = dx + x;
                    if ox < 0 || ox >= ow {
                        continue;
                    }
                    let sx = ((x as f32 / kx) as i32).min(px.w - 1);
                    let si = ((sy * px.w + sx) * 4) as usize;
                    let oi = ((oy * ow + ox) * 4) as usize;
                    let a = px.rgba[si + 3] as u32;
                    if a == 255 {
                        out[oi..oi + 4].copy_from_slice(&px.rgba[si..si + 4]);
                    } else if a > 0 {
                        // premultiplied "over"
                        for c in 0..4 {
                            let d = out[oi + c] as u32;
                            out[oi + c] = (px.rgba[si + c] as u32 + d * (255 - a) / 255) as u8;
                        }
                    }
                }
            }
        },
        |_, _, _| true,
    );
}

impl State {
    fn compose(&mut self) {
        let Some(id) = self.shown else { return };
        if !self.taken.load(Ordering::Acquire) {
            return;
        }
        let Some(w) = self.wins.iter_mut().find(|w| w.id == id && w.dirty) else { return };
        w.dirty = false;
        if self.gpu {
            self.compose_scene(id);
            return;
        }
        let (ow, oh) = (self.size.0 * SCALE, self.size.1 * SCALE);
        let mut out = vec![0u8; (ow * oh * 4) as usize];
        let off = geometry_offset(&w.top);
        if std::env::var_os("CHEIP_WL_DEBUG").is_some() {
            debug_tree(w.top.wl_surface(), off);
        }
        paint_tree(w.top.wl_surface(), Point::from((-off.x, -off.y)), &mut out, ow, oh);
        for (p, pid) in &self.popups {
            if *pid != id {
                continue;
            }
            let g = p.with_pending_state(|s| s.geometry);
            paint_tree(p.wl_surface(), Point::from((g.loc.x - off.x, g.loc.y - off.y)), &mut out, ow, oh);
        }
        self.taken.store(false, Ordering::Release);
        (self.ui)(ToUi::Frame { id, w: ow as u32, h: oh as u32, rgba: out });
        let t = self.start.elapsed().as_millis() as u32;
        send_frames(w_surface(&self.wins, id).as_ref(), t);
        for (p, pid) in &self.popups {
            if *pid == id {
                send_frames(Some(p.wl_surface()), t);
            }
        }
    }

    /// GPU path: every surface of the window as its own layer
    fn compose_scene(&mut self, id: u32) {
        let Some(w) = self.wins.iter().find(|w| w.id == id) else { return };
        let off = geometry_offset(&w.top);
        let mut roots: Vec<(WlSurface, Point<i32, Logical>)> = vec![(w.top.wl_surface().clone(), Point::from((-off.x, -off.y)))];
        for (p, pid) in &self.popups {
            if *pid == id {
                let g = p.with_pending_state(|s| s.geometry);
                roots.push((p.wl_surface().clone(), Point::from((g.loc.x - off.x, g.loc.y - off.y))));
            }
        }
        // surfaces in drawing order with their place
        let mut list: Vec<(WlSurface, Point<i32, Logical>)> = Vec::new();
        for (root, at) in &roots {
            with_surface_tree_downward(
                root,
                *at,
                |_, states, loc| {
                    let mut loc = *loc;
                    if states.role == Some("subsurface") {
                        loc += states.cached_state.get::<SubsurfaceCachedState>().current().location;
                    }
                    TraversalAction::DoChildren(loc)
                },
                |surf, states, loc| {
                    let mut loc = *loc;
                    if states.role == Some("subsurface") {
                        loc += states.cached_state.get::<SubsurfaceCachedState>().current().location;
                    }
                    list.push((surf.clone(), loc));
                },
                |_, _, _| true,
            );
        }
        let mut layers = Vec::new();
        for (surf, loc) in &list {
            let key = surf.id().protocol_id() as u64;
            let layer = with_states(surf, |st| {
                if let Some(slot) = st.data_map.get::<Mutex<Option<SurfaceDma>>>() {
                    let mut slot = slot.lock().unwrap();
                    if let Some(d) = slot.as_mut() {
                        let size = d.dma.size();
                        let sc = d.scale.max(1) as f32;
                        let content = if d.fresh {
                            d.fresh = false;
                            let fd = d.dma.handles().next().and_then(|f| f.try_clone_to_owned().ok())?;
                            let fmt = d.dma.format();
                            Some((
                                LayerContent::Dma {
                                    w: size.w,
                                    h: size.h,
                                    fourcc: fmt.code as u32,
                                    modifier: u64::from(fmt.modifier),
                                    fd,
                                    offset: d.dma.offsets().next().unwrap_or(0),
                                    stride: d.dma.strides().next().unwrap_or(0),
                                    token: 0,
                                },
                                Some(d.buf.clone()),
                            ))
                        } else {
                            Some((LayerContent::Keep, None))
                        }?;
                        let _ = sc;
                        let (pw, ph) = surface_points(st, size.w, size.h, d.scale);
                        return Some((pw, ph, content));
                    }
                }
                let px = st.data_map.get::<Mutex<SurfacePixels>>()?;
                let mut px = px.lock().unwrap();
                if px.w == 0 {
                    return None;
                }
                let sc = px.scale.max(1) as f32;
                let content = if px.version != px.sent {
                    px.sent = px.version;
                    (LayerContent::Rgba { buf: slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&px.rgba, px.w as u32, px.h as u32) }, None)
                } else {
                    (LayerContent::Keep, None)
                };
                let _ = sc;
                let (pw, ph) = surface_points(st, px.w, px.h, px.scale);
                Some((pw, ph, content))
            });
            let Some((lw, lh, (mut content, buf))) = layer else { continue };
            if let (LayerContent::Dma { token, .. }, Some(buf)) = (&mut content, buf) {
                self.next_token += 1;
                *token = self.next_token;
                self.held.insert(self.next_token, buf);
            }
            layers.push(Layer { key, x: loc.x as f32, y: loc.y as f32, w: lw, h: lh, content });
        }
        self.taken.store(false, Ordering::Release);
        (self.ui)(ToUi::Scene { id, layers });
        let t = self.start.elapsed().as_millis() as u32;
        for (root, _) in &roots {
            send_frames(Some(root), t);
        }
    }

    /// The surface under a point of window `id` (points), and where it starts
    fn surface_at(&self, id: u32, x: f64, y: f64) -> Option<(WlSurface, Point<f64, Logical>)> {
        let w = self.wins.iter().find(|w| w.id == id)?;
        let off = geometry_offset(&w.top);
        // popups first (they are on top)
        for (p, pid) in self.popups.iter().rev() {
            if *pid != id {
                continue;
            }
            let g = p.with_pending_state(|s| s.geometry);
            let (px, py) = ((g.loc.x - off.x) as f64, (g.loc.y - off.y) as f64);
            if x >= px && y >= py && x < px + g.size.w as f64 && y < py + g.size.h as f64 {
                return Some((p.wl_surface().clone(), Point::from((px, py))));
            }
        }
        Some((w.top.wl_surface().clone(), Point::from((-off.x as f64, -off.y as f64))))
    }

    fn handle(&mut self, msg: ToWl) {
        let t = self.start.elapsed().as_millis() as u32;
        match msg {
            ToWl::Touch { id, kind, slot, x, y } => {
                let Some(touch) = self.seat.get_touch() else { return };
                let loc: Point<f64, Logical> = (x, y).into();
                match kind {
                    0 => {
                        let focus = self.surface_at(id, x, y);
                        if let Some(f) = &focus {
                            self.touch_focus.insert(slot, f.clone());
                            if let Some(k) = self.seat.get_keyboard() {
                                let mut root = f.0.clone();
                                while let Some(p) = get_parent(&root) {
                                    root = p;
                                }
                                if k.current_focus().as_ref() != Some(&root) {
                                    k.set_focus(self, Some(root), SERIAL_COUNTER.next_serial());
                                }
                            }
                        }
                        touch.down(self, focus, &DownEvent { slot: Some(slot as u32).into(), location: loc, serial: SERIAL_COUNTER.next_serial(), time: t });
                    }
                    1 => {
                        let focus = self.touch_focus.get(&slot).cloned();
                        touch.motion(self, focus, &MotionEvent { slot: Some(slot as u32).into(), location: loc, time: t });
                    }
                    _ => {
                        touch.up(self, &UpEvent { slot: Some(slot as u32).into(), serial: SERIAL_COUNTER.next_serial(), time: t });
                        self.touch_focus.remove(&slot);
                    }
                }
                touch.frame(self);
            }
            ToWl::Text(s) if self.text_active() => {
                if let Some(ti) = self.seat.user_data().get::<TextInputHandle>() {
                    ti.with_active_text_input(|t, _| t.commit_string(Some(s.clone())));
                    ti.done(false);
                }
            }
            ToWl::Key(14) if self.text_active() => {
                if let Some(ti) = self.seat.user_data().get::<TextInputHandle>() {
                    ti.with_active_text_input(|t, _| t.delete_surrounding_text(1, 0));
                    ti.done(false);
                }
            }
            ToWl::Text(s) => {
                for c in s.chars() {
                    if let Some((code, shift)) = keycode(c) {
                        self.key(code, shift, t);
                    }
                }
            }
            ToWl::Key(code) => self.key(code, false, t),
            ToWl::Chord(mods, code) => {
                let Some(k) = self.seat.get_keyboard() else { return };
                use smithay::backend::input::KeyState;
                for m in &mods {
                    k.input::<(), _>(self, (m + 8).into(), KeyState::Pressed, SERIAL_COUNTER.next_serial(), t, |_, _, _| FilterResult::Forward);
                }
                self.key(code, false, t);
                for m in mods.iter().rev() {
                    k.input::<(), _>(self, (m + 8).into(), KeyState::Released, SERIAL_COUNTER.next_serial(), t, |_, _, _| FilterResult::Forward);
                }
            }
            ToWl::Size { w, h } => {
                self.size = (w, h);
                for win in &self.wins {
                    win.top.with_pending_state(|s| s.size = Some((w, h).into()));
                    win.top.send_pending_configure();
                }
            }
            ToWl::Close { id } => {
                if let Some(w) = self.wins.iter().find(|w| w.id == id) {
                    w.top.send_close();
                }
            }
            ToWl::Gpu(on) => {
                self.gpu = on;
                GPU.store(on, Ordering::Relaxed);
            }
            ToWl::Release(token) => {
                if let Some(b) = self.held.remove(&token) {
                    b.release();
                }
            }
            ToWl::Show(id) => {
                self.shown = id;
                if let Some(w) = id.and_then(|id| self.wins.iter_mut().find(|w| w.id == id)) {
                    w.dirty = true;
                }
            }
        }
    }

    fn text_active(&self) -> bool {
        let mut any = false;
        if let Some(ti) = self.seat.user_data().get::<TextInputHandle>() {
            ti.with_active_text_input(|_, _| any = true);
        }
        any
    }

    /// text-input-v3 without an input method program: the shell's keyboard is
    /// the input method. Tell the app's text fields they have focus, and tell
    /// the shell when one of them wants text
    fn text_input_tick(&mut self) {
        let Some(ti) = self.seat.user_data().get::<TextInputHandle>().cloned() else { return };
        let focus = self.seat.get_keyboard().and_then(|k| k.current_focus());
        let mut n = 0;
        ti.with_focused_text_input(|_, _| n += 1);
        if (focus != self.ti_focus || n != self.ti_seen) && std::env::var_os("CHEIP_WL_DEBUG").is_some() {
            eprintln!("text input: focus {:?} -> {:?}, instances {} -> {n}", self.ti_focus.as_ref().map(|s| s.id()), focus.as_ref().map(|s| s.id()), self.ti_seen);
        }
        if focus != self.ti_focus || n != self.ti_seen {
            if focus != self.ti_focus {
                ti.leave();
                ti.set_focus(focus.clone());
            }
            ti.enter();
            self.ti_focus = focus;
            self.ti_seen = n;
        }
        let want = self.text_active();
        if want != self.kb_wanted && std::env::var_os("CHEIP_WL_DEBUG").is_some() {
            eprintln!("text input: active {want}, focused instances {n}");
        }
        if want != self.kb_wanted {
            self.kb_wanted = want;
            (self.ui)(ToUi::Keyboard(want));
        }
    }

    fn key(&mut self, code: u32, shift: bool, t: u32) {
        let Some(k) = self.seat.get_keyboard() else { return };
        use smithay::backend::input::KeyState;
        const SHIFT: u32 = 42;
        if shift {
            k.input::<(), _>(self, (SHIFT + 8).into(), KeyState::Pressed, SERIAL_COUNTER.next_serial(), t, |_, _, _| FilterResult::Forward);
        }
        k.input::<(), _>(self, (code + 8).into(), KeyState::Pressed, SERIAL_COUNTER.next_serial(), t, |_, _, _| FilterResult::Forward);
        k.input::<(), _>(self, (code + 8).into(), KeyState::Released, SERIAL_COUNTER.next_serial(), t, |_, _, _| FilterResult::Forward);
        if shift {
            k.input::<(), _>(self, (SHIFT + 8).into(), KeyState::Released, SERIAL_COUNTER.next_serial(), t, |_, _, _| FilterResult::Forward);
        }
    }
}

fn w_surface(wins: &[Win], id: u32) -> Option<WlSurface> {
    wins.iter().find(|w| w.id == id).map(|w| w.top.wl_surface().clone())
}

fn send_frames(surface: Option<&WlSurface>, time: u32) {
    let Some(surface) = surface else { return };
    with_surface_tree_downward(
        surface,
        (),
        |_, _, _| TraversalAction::DoChildren(()),
        |_, states, _| {
            for cb in states.cached_state.get::<SurfaceAttributes>().current().frame_callbacks.drain(..) {
                cb.done(time);
            }
        },
        |_, _, _| true,
    );
}

/// US layout evdev key code for a character, and whether it needs shift
pub fn keycode(c: char) -> Option<(u32, bool)> {
    const ROW1: &str = "1234567890";
    const QWERTY: &str = "qwertyuiop";
    const ASDF: &str = "asdfghjkl";
    const ZXCV: &str = "zxcvbnm";
    let lower = c.to_ascii_lowercase();
    let shift = c.is_ascii_uppercase();
    if let Some(i) = ROW1.find(c) {
        return Some((2 + i as u32, false));
    }
    if let Some(i) = QWERTY.find(lower) {
        return Some((16 + i as u32, shift));
    }
    if let Some(i) = ASDF.find(lower) {
        return Some((30 + i as u32, shift));
    }
    if let Some(i) = ZXCV.find(lower) {
        return Some((44 + i as u32, shift));
    }
    Some(match c {
        ' ' => (57, false),
        '\n' => (28, false),
        '\t' => (15, false),
        '-' => (12, false),
        '_' => (12, true),
        '=' => (13, false),
        '+' => (13, true),
        '[' => (26, false),
        '{' => (26, true),
        ']' => (27, false),
        '}' => (27, true),
        ';' => (39, false),
        ':' => (39, true),
        '\'' => (40, false),
        '"' => (40, true),
        '`' => (41, false),
        '~' => (41, true),
        '\\' => (43, false),
        '|' => (43, true),
        ',' => (51, false),
        '<' => (51, true),
        '.' => (52, false),
        '>' => (52, true),
        '/' => (53, false),
        '?' => (53, true),
        '!' => (2, true),
        '@' => (3, true),
        '#' => (4, true),
        '$' => (5, true),
        '%' => (6, true),
        '^' => (7, true),
        '&' => (8, true),
        '*' => (9, true),
        '(' => (10, true),
        ')' => (11, true),
        _ => return None,
    })
}

/// Start the compositor thread. `ui` is called on that thread with every
/// event for the shell (it should hand it over to the UI thread)
pub fn start(ui: impl Fn(ToUi) + Send + 'static) -> Option<Handle> {
    let (tx, rx) = channel::channel::<ToWl>();
    let taken = Arc::new(AtomicBool::new(true));
    let taken2 = taken.clone();
    let (stx, srx) = std::sync::mpsc::channel::<Option<String>>();
    std::thread::Builder::new()
        .name("wayland".into())
        .spawn(move || {
            let mut event_loop: EventLoop<State> = match EventLoop::try_new() {
                Ok(l) => l,
                Err(e) => {
                    eprintln!("wayland: event loop: {e}");
                    let _ = stx.send(None);
                    return;
                }
            };
            let display: Display<State> = match Display::new() {
                Ok(d) => d,
                Err(e) => {
                    eprintln!("wayland: display: {e}");
                    let _ = stx.send(None);
                    return;
                }
            };
            let dh = display.handle();
            let mut seat_state = SeatState::new();
            let mut seat = seat_state.new_wl_seat(&dh, "cheip");
            let _ = seat.add_keyboard(XkbConfig::default(), 400, 40);
            let _ = seat.add_touch();
            let output = Output::new(
                "cheip".into(),
                PhysicalProperties { size: (62, 110).into(), subpixel: Subpixel::Unknown, make: "Cheip".into(), model: "Phone".into() },
            );
            let mode = Mode { size: (360 * SCALE, 640 * SCALE).into(), refresh: 60_000 };
            output.change_current_state(Some(mode), Some(Transform::Normal), Some(Scale::Integer(SCALE)), Some((0, 0).into()));
            output.set_preferred(mode);
            let _ = output.create_global::<State>(&dh);
            let mut dmabuf = DmabufState::new();
            let formats: Vec<Format> = [Fourcc::Argb8888, Fourcc::Xrgb8888, Fourcc::Abgr8888, Fourcc::Xbgr8888]
                .into_iter()
                .map(|code| Format { code, modifier: Modifier::Linear })
                .collect();
            let dmabuf_global = Some(dmabuf.create_global::<State>(&dh, formats));
            let mut state = State {
                dmabuf,
                _dmabuf_global: dmabuf_global,
                compositor: CompositorState::new::<State>(&dh),
                xdg: XdgShellState::new::<State>(&dh),
                shm: ShmState::new::<State>(&dh, vec![]),
                data_device: DataDeviceState::new::<State>(&dh),
                _outputs: OutputManagerState::new_with_xdg_output::<State>(&dh),
                seat_state,
                output,
                seat,
                wins: Vec::new(),
                popups: Vec::new(),
                next_id: 0,
                shown: None,
                size: (360, 612),
                ui: Box::new(ui),
                taken: taken2,
                start: Instant::now(),
                touch_focus: HashMap::new(),
                gpu: false,
                held: HashMap::new(),
                next_token: 0,
                _text_input: TextInputManagerState::new::<State>(&dh),
                _viewporter: ViewporterState::new::<State>(&dh),
                ti_seen: 0,
                ti_focus: None,
                kb_wanted: false,
            };
            let source = match ListeningSocketSource::new_auto() {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("wayland: socket: {e}");
                    let _ = stx.send(None);
                    return;
                }
            };
            let _ = stx.send(Some(source.socket_name().to_string_lossy().into_owned()));
            let lh = event_loop.handle();
            let mut dh2 = dh.clone();
            let _ = lh.insert_source(source, move |stream, _, _| {
                let _ = dh2.insert_client(stream, Arc::new(ClientState::default()));
            });
            let _ = lh.insert_source(Generic::new(display, Interest::READ, smithay::reexports::calloop::Mode::Level), |_, d, state| {
                unsafe {
                    let _ = d.get_mut().dispatch_clients(state);
                }
                Ok(PostAction::Continue)
            });
            let _ = lh.insert_source(rx, |ev, _, state| {
                if let channel::Event::Msg(m) = ev {
                    state.handle(m);
                }
            });
            let mut dh3 = dh.clone();
            loop {
                // Sleep until something happens when no app is on screen: a 16 ms
                // tick forever kept the CPU awake all night with the screen off
                let tick = if state.shown.is_some() { Some(Duration::from_millis(16)) } else { None };
                if event_loop.dispatch(tick, &mut state).is_err() {
                    break;
                }
                state.text_input_tick();
                state.compose();
                let _ = dh3.flush_clients();
            }
        })
        .ok()?;
    let socket = srx.recv().ok().flatten()?;
    Some(Handle { tx, taken, socket })
}
