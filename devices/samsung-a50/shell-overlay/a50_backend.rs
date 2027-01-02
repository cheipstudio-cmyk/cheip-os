//! A50 display + touch backend for the Slint shell: software renderer -> ION dma-buf -> DECON BUFFER window.
//! No DRM/KMS needed. Drop-in module for cheip-shell, enabled by the `a50` cargo feature (see cheip/apply.sh).
use slint::platform::software_renderer::{MinimalSoftwareWindow, PremultipliedRgbaColor, RepaintBufferType};
use slint::platform::{EventLoopProxy, Platform, WindowAdapter, WindowEvent};
use slint::{EventLoopError, LogicalPosition, PhysicalSize, PlatformError};
use std::os::fd::RawFd;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

const W: usize = 1080;
const H: usize = 2340;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Frame { x: i32, y: i32, w: u32, h: u32, f_w: u32, f_h: u32 }
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Rect { x: i32, y: i32, w: u32, h: u32 }
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Dpp { addr: [u64; 3], rot: u32, eq: u32, comp: u32, hdr: u32, minl: u32, maxl: u32 }
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Win {
    state: u32, _pad: u32,
    fd_idma: [i32; 3], acq_fence: i32, rel_fence: i32, plane_alpha: i32, blending: u32, idma_type: u32, format: u32,
    dpp: Dpp, block: Rect, transp: Rect, opaque: Rect, src: Frame, dst: Frame,
    protection: u8, compression: u8, _tail: [u8; 6],
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct WData { retire_fence: i32, fd_odma: i32, config: [Win; 5], remained: i32, rsv: [u32; 7] }
const _: () = assert!(std::mem::size_of::<Win>() == 200);
const _: () = assert!(std::mem::size_of::<WData>() == 1040);
#[repr(C)]
struct IonNew { len: u64, heap: u32, flags: u32, fd: u32, unused: u32 }
const S3CFB_WIN_CONFIG: libc::c_ulong = (0x4000_0000u32 | (1040u32 << 16) | ((b'F' as u32) << 8) | 209u32) as libc::c_ulong;
const ION_NEW_ALLOC: libc::c_ulong = 0xC018_4900;
const FBIOBLANK: libc::c_ulong = 0x4611;

struct Panel { fb: RawFd, buf_fd: RawFd, map: *mut u32, fmt: u32 }

impl Panel {
    fn open() -> Result<Panel, String> {
        unsafe {
            let fb = libc::open(b"/dev/fb0\0".as_ptr() as _, libc::O_RDWR);
            if fb < 0 { return Err("cannot open /dev/fb0".into()); }
            let ion = libc::open(b"/dev/ion\0".as_ptr() as _, libc::O_RDWR);
            if ion < 0 { return Err("cannot open /dev/ion".into()); }
            let mut a = IonNew { len: (W * H * 4) as u64, heap: 1, flags: 0, fd: 0, unused: 0 };
            if libc::ioctl(ion, ION_NEW_ALLOC, &mut a as *mut IonNew) != 0 { return Err("ION alloc failed".into()); }
            let p = libc::mmap(std::ptr::null_mut(), W * H * 4, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_SHARED, a.fd as i32, 0);
            if p == libc::MAP_FAILED { return Err("mmap failed".into()); }
            let fmt = std::env::var("A50_FMT").ok().and_then(|v| v.parse::<u32>().ok()).filter(|v| *v <= 7).unwrap_or(3);
            Ok(Panel { fb, buf_fd: a.fd as i32, map: p as *mut u32, fmt })
        }
    }
    fn unblank(&self) { unsafe { libc::ioctl(self.fb, FBIOBLANK, 0) }; }
    fn show(&self, sw: u32, sh: u32) -> bool {
        let mut d = WData::default();
        d.retire_fence = -1; d.fd_odma = -1;
        let c = &mut d.config[0];
        c.state = 2; c.fd_idma = [self.buf_fd, -1, -1]; c.acq_fence = -1; c.rel_fence = -1; c.plane_alpha = 255;
        c.blending = 0; c.idma_type = 2; c.format = self.fmt;
        c.src = Frame { x: 0, y: 0, w: sw, h: sh, f_w: sw, f_h: sh };
        c.dst = Frame { x: 0, y: 0, w: W as u32, h: H as u32, f_w: W as u32, f_h: H as u32 };
        let rc;
        unsafe {
            rc = libc::ioctl(self.fb, S3CFB_WIN_CONFIG, &mut d as *mut WData);
            if d.retire_fence >= 0 { libc::close(d.retire_fence); }
            if d.config[0].rel_fence >= 0 { libc::close(d.config[0].rel_fence); }
        }
        rc == 0
    }
}

/// Touch from sec_touchscreen (evdev, single finger).
struct Touch { fd: RawFd, maxx: i32, maxy: i32, x: i32, y: i32, slot: i32, down: bool, was_down: bool, have: bool }
impl Touch {
    fn open() -> Option<Touch> {
        for i in 0..16 {
            let p = format!("/dev/input/event{i}\0");
            let fd = unsafe { libc::open(p.as_ptr() as _, libc::O_RDONLY | libc::O_NONBLOCK) };
            if fd < 0 { continue; }
            let mut name = [0u8; 256];
            unsafe { libc::ioctl(fd, 0x8100_4506, name.as_mut_ptr()) };
            let nm = String::from_utf8_lossy(&name).to_string();
            if nm.contains("touchscreen") {
                let mut ab = [0i32; 6];
                let mut maxx = 1079; let mut maxy = 2339;
                unsafe {
                    if libc::ioctl(fd, 0x8018_4575, ab.as_mut_ptr()) == 0 && ab[2] > 0 { maxx = ab[2]; }
                    if libc::ioctl(fd, 0x8018_4576, ab.as_mut_ptr()) == 0 && ab[2] > 0 { maxy = ab[2]; }
                }
                return Some(Touch { fd, maxx, maxy, x: 0, y: 0, slot: 0, down: false, was_down: false, have: false });
            }
            unsafe { libc::close(fd) };
        }
        None
    }
    /// Reads pending events; returns (event kind, physical x, y): 0 press, 1 move, 2 release
    fn poll(&mut self) -> Vec<(u8, i32, i32)> {
        let mut out = Vec::new();
        let mut buf = [0u8; 24 * 32];
        loop {
            let n = unsafe { libc::read(self.fd, buf.as_mut_ptr() as _, buf.len()) };
            if n < 24 { break; }
            let mut o = 0usize;
            while o + 24 <= n as usize {
                let ty = u16::from_ne_bytes([buf[o + 16], buf[o + 17]]);
                let co = u16::from_ne_bytes([buf[o + 18], buf[o + 19]]);
                let va = i32::from_ne_bytes([buf[o + 20], buf[o + 21], buf[o + 22], buf[o + 23]]);
                if ty == 3 {
                    match co {
                        0x2f => self.slot = va,
                        0x35 if self.slot == 0 => { self.x = va; self.have = true; }
                        0x36 if self.slot == 0 => { self.y = va; self.have = true; }
                        0x39 if self.slot == 0 => self.down = va >= 0,
                        _ => {}
                    }
                } else if ty == 1 && co == 0x14a { self.down = va != 0; }
                else if ty == 0 && co == 0 && self.have {
                    let px = (self.x as i64 * W as i64 / self.maxx.max(1) as i64) as i32;
                    let py = (self.y as i64 * H as i64 / self.maxy.max(1) as i64) as i32;
                    if self.down && !self.was_down { out.push((0, px, py)); }
                    else if self.down { out.push((1, px, py)); }
                    else if !self.down && self.was_down { out.push((2, px, py)); }
                    self.was_down = self.down;
                }
                o += 24;
            }
        }
        out
    }
}

/// Convert one run of Slint pixels (bytes R,G,B,A) into panel words, optionally scaling up by `div` (1 or 2).
/// fmt 3 = BGRA word 0xFFRRGGBB (default); fmt 2 = RGBA bytes copied as they are (A50_FMT=2).
#[inline(always)]
fn conv_px(p: &PremultipliedRgbaColor, rgba_direct: bool) -> u32 {
    let (r, g, b) = (p.red as u32, p.green as u32, p.blue as u32);
    if rgba_direct { 0xFF00_0000 | (b << 16) | (g << 8) | r } else { 0xFF00_0000 | (r << 16) | (g << 8) | b }
}
unsafe fn blit_box(src: *const PremultipliedRgbaColor, rw: usize, dst: *mut u32, stride: usize, ox: usize, oy: usize, w: usize, h: usize, div: usize, rgba_direct: bool) {
    // Build each output row once in cached memory, then copy it (memcpy = wide stores) to the uncached ION buffer.
    let mut tmp = [0u32; W];
    let n = w * div;
    for y in oy..oy + h {
        let srow = src.add(y * rw + ox);
        if div == 1 {
            for x in 0..w { tmp[x] = conv_px(&*srow.add(x), rgba_direct); }
        } else {
            for x in 0..w {
                let c = conv_px(&*srow.add(x), rgba_direct);
                for dx in 0..div { tmp[x * div + dx] = c; }
            }
        }
        for dy in 0..div {
            let drow = dst.add((y * div + dy) * stride + ox * div);
            std::ptr::copy_nonoverlapping(tmp.as_ptr(), drow, n);
        }
    }
}

type Job = Box<dyn FnOnce() + Send>;
struct Shared { jobs: Mutex<Vec<Job>>, quit: std::sync::atomic::AtomicBool, wake_w: RawFd }
struct Proxy(Arc<Shared>);
impl EventLoopProxy for Proxy {
    fn quit_event_loop(&self) -> Result<(), EventLoopError> {
        self.0.quit.store(true, std::sync::atomic::Ordering::SeqCst);
        unsafe { libc::write(self.0.wake_w, b"q".as_ptr() as _, 1) };
        Ok(())
    }
    fn invoke_from_event_loop(&self, event: Job) -> Result<(), EventLoopError> {
        self.0.jobs.lock().unwrap().push(event);
        unsafe { libc::write(self.0.wake_w, b"j".as_ptr() as _, 1) };
        Ok(())
    }
}

pub struct A50Platform {
    window: Rc<MinimalSoftwareWindow>,
    shared: Arc<Shared>,
    wake_r: RawFd,
    scale: f32,
    div: usize,
}

impl A50Platform {
    pub fn new() -> Result<A50Platform, String> {
        let scale = std::env::var("SLINT_SCALE_FACTOR").ok().and_then(|v| v.parse::<f32>().ok()).filter(|v| *v >= 0.5 && *v <= 8.0).unwrap_or(3.0);
        // A50_DIV=2/3/4 renders at 1/2, 1/3, 1/4 resolution (4x/9x/16x fewer pixels) and scales up: smoother animation, softer picture
        let div = std::env::var("A50_DIV").ok().and_then(|v| v.parse::<usize>().ok()).filter(|v| (1..=4).contains(v)).unwrap_or(1);
        let window = MinimalSoftwareWindow::new(RepaintBufferType::ReusedBuffer);
        window.set_size(PhysicalSize::new((W / div) as u32, (H / div) as u32));
        window.dispatch_event(WindowEvent::ScaleFactorChanged { scale_factor: scale / div as f32 });
        let mut fds = [0i32; 2];
        if unsafe { libc::pipe2(fds.as_mut_ptr(), libc::O_CLOEXEC | libc::O_NONBLOCK) } != 0 { return Err("pipe2 failed".into()); }
        let shared = Arc::new(Shared { jobs: Mutex::new(Vec::new()), quit: Default::default(), wake_w: fds[1] });
        Ok(A50Platform { window, shared, wake_r: fds[0], scale, div })
    }
}

impl Platform for A50Platform {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> { Ok(self.window.clone()) }
    fn new_event_loop_proxy(&self) -> Option<Box<dyn EventLoopProxy>> { Some(Box::new(Proxy(self.shared.clone()))) }

    fn run_event_loop(&self) -> Result<(), PlatformError> {
        let panel = Panel::open().map_err(PlatformError::Other)?;
        panel.unblank();
        let mut touch = Touch::open();
        if touch.is_none() { eprintln!("a50 backend: no touchscreen found"); }
        let div = self.div;
        let (rw, rh) = (W / div, H / div);
        let mut rgba = vec![PremultipliedRgbaColor { red: 0, green: 0, blue: 0, alpha: 255 }; rw * rh];
        let scale = self.scale;
        let direct = panel.fmt == 2;
        // A50_HWSCALE=1 (with A50_DIV>1): write only the small buffer; the display window scales it up in hardware
        let hw = div > 1 && std::env::var_os("A50_HWSCALE").is_some();
        let (bstride, bdiv) = if hw { (rw, 1usize) } else { (W, div) };
        let (sw, sh) = if hw { (rw as u32, rh as u32) } else { (W as u32, H as u32) };
        let mut hw_err_logged = false;
        let perf = std::env::var_os("A50_PERF").is_some();
        let (mut t_render, mut t_conv, mut t_flip, mut frames) = (0u128, 0u128, 0u128, 0u32);
        let mut t_report = std::time::Instant::now();
        let mut first = true;
        while !self.shared.quit.load(std::sync::atomic::Ordering::SeqCst) {
            let frame_t0 = std::time::Instant::now();
            slint::platform::update_timers_and_animations();
            // jobs queued by invoke_from_event_loop
            let jobs: Vec<Job> = std::mem::take(&mut *self.shared.jobs.lock().unwrap());
            for j in jobs { j(); }
            if let Some(t) = touch.as_mut() {
                for (k, px, py) in t.poll() {
                    let pos = LogicalPosition::new(px as f32 / scale, py as f32 / scale);
                    let ev = match k {
                        0 => WindowEvent::PointerPressed { position: pos, button: PointerButton::Left },
                        1 => WindowEvent::PointerMoved { position: pos },
                        _ => WindowEvent::PointerReleased { position: pos, button: PointerButton::Left },
                    };
                    self.window.dispatch_event(ev);
                    if k == 2 { self.window.dispatch_event(WindowEvent::PointerExited); }
                }
            }
            let m = self.window.clone();
            let (mut tr, mut tc) = (0u128, 0u128);
            let drew = m.draw_if_needed(|renderer| {
                let t0 = std::time::Instant::now();
                let region = renderer.render(&mut rgba[..], rw);
                let t1 = std::time::Instant::now();
                let boxes: Vec<_> = if first { vec![((0i32, 0i32), (rw as i32, rh as i32))] } else {
                    region.iter().map(|(o, s)| ((o.x, o.y), (s.width as i32, s.height as i32))).collect()
                };
                for ((ox, oy), (w, h)) in boxes {
                    let x0 = ox.max(0) as usize; let y0 = oy.max(0) as usize;
                    let x1 = ((ox + w).max(0) as usize).min(rw); let y1 = ((oy + h).max(0) as usize).min(rh);
                    if x1 > x0 && y1 > y0 {
                        unsafe { blit_box(rgba.as_ptr(), rw, panel.map, bstride, x0, y0, x1 - x0, y1 - y0, bdiv, direct) };
                    }
                }
                tr = (t1 - t0).as_micros(); tc = t1.elapsed().as_micros();
            });
            if drew {
                let t2 = std::time::Instant::now();
                if !panel.show(sw, sh) && !hw_err_logged { hw_err_logged = true; eprintln!("a50 backend: WIN_CONFIG ioctl failed (hw={}), errno={}", hw, std::io::Error::last_os_error()); }
                first = false;
                if perf {
                    t_render += tr; t_conv += tc; t_flip += t2.elapsed().as_micros(); frames += 1;
                }
            }
            if perf && t_report.elapsed() >= Duration::from_secs(1) {
                if frames > 0 {
                    let f = frames as u128;
                    eprintln!("a50 perf: fps={} render={}us conv={}us flip={}us (avg per frame, div={}, fmt={}, hw={})", frames, t_render / f, t_conv / f, t_flip / f, div, panel.fmt, hw as u8);
                }
                t_render = 0; t_conv = 0; t_flip = 0; frames = 0; t_report = std::time::Instant::now();
            }
            // wait: animations = rest of the 16.6 ms frame budget (0 when the frame already took longer), else until the next timer, input or wake-up
            const BUDGET_NS: i64 = 16_600_000;
            let spent_ns = frame_t0.elapsed().as_nanos().min(i64::MAX as u128) as i64;
            let rest_ns = (BUDGET_NS - spent_ns).max(0);
            let mut wait_ns: i64 = if self.window.has_active_animations() { rest_ns } else {
                slint::platform::duration_until_next_timer_update().map(|d: Duration| d.as_nanos().min(1_000_000_000) as i64).unwrap_or(1_000_000_000)
            };
            if drew { wait_ns = wait_ns.min(rest_ns); }
            let mut pf = [
                libc::pollfd { fd: self.wake_r, events: libc::POLLIN, revents: 0 },
                libc::pollfd { fd: touch.as_ref().map(|t| t.fd).unwrap_or(-1), events: libc::POLLIN, revents: 0 },
            ];
            let ts = libc::timespec { tv_sec: (wait_ns / 1_000_000_000) as _, tv_nsec: (wait_ns % 1_000_000_000) as _ };
            unsafe { libc::ppoll(pf.as_mut_ptr(), 2, &ts, std::ptr::null()) };
            if pf[0].revents != 0 { let mut b = [0u8; 64]; unsafe { libc::read(self.wake_r, b.as_mut_ptr() as _, 64) }; }
        }
        Ok(())
    }
}

use slint::platform::PointerEventButton as PointerButton;

/// Call once at the start of main(), before the first window is created.
pub fn init() -> Result<(), PlatformError> {
    let p = A50Platform::new().map_err(PlatformError::Other)?;
    slint::platform::set_platform(Box::new(p)).map_err(|e| PlatformError::Other(format!("{e:?}")))
}
