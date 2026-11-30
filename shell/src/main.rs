use cheip_shell::controller;
use cheip_shell::store::Store;
use cheip_shell::AppWindow;
use slint::ComponentHandle;

fn main() -> Result<(), slint::PlatformError> {
    // Sul telefono il backend arriva da SLINT_BACKEND (linuxkms-femtovg o linuxkms-software),
    // impostato dal servizio di avvio in base alla presenza della GPU.
    let ui = AppWindow::new()?;
    // Which renderer really runs: SLINT_BACKEND asks, the GPU adapter answers
    // in CHEIP_RENDERER (it falls back to the CPU when the GPU path fails)
    let backend = std::env::var("SLINT_BACKEND").unwrap_or_default();
    let on_cpu = backend.contains("software") || std::env::var("CHEIP_RENDERER").map(|r| r == "software").unwrap_or(false);
    eprintln!("cheip-shell: backend {backend}, renderer {}", if on_cpu { "CPU" } else { "GPU" });
    if on_cpu {
        // Software rendering: instant transitions, flat shadows
        ui.global::<cheip_shell::Theme>().set_lite(true);
    } else if backend.contains("femtovg") || backend.contains("skia") {
        // GPU: animations stay, blurred shadows go (see Theme.flat)
        ui.global::<cheip_shell::Theme>().set_flat(true);
    }
    let store = Store::open(Store::data_dir());
    let _state = controller::wire(&ui, store, chrono::Local::now().naive_local(), true);
    let _timers = controller::start_timers(&ui, &_state);
    // Tasti volume e accensione dal kernel
    cheip_shell::keys::listen(|k| {
        let _ = slint::invoke_from_event_loop(move || controller::on_key(k));
    });
    ui.run()
}
