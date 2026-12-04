use tauri::{Manager, WindowBuilder, WindowUrl};

pub fn setup_tray(_app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    // La bandeja del sistema se configura desde tauri.conf.json (systemTray).
    Ok(())
}

/// Abre o enfoca la ventana compacta siempre-visible.
pub fn open_compact_window(app: tauri::AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(window) = app.get_window("compact") {
        window.show()?;
        window.set_focus()?;
        return Ok(());
    }

    WindowBuilder::new(&app, "compact", WindowUrl::App("compact.html".into()))
        .title("Find Your Port")
        .inner_size(320.0, 420.0)
        .min_inner_size(280.0, 320.0)
        .always_on_top(true)
        .resizable(false)
        .decorations(true)
        .build()?;

    Ok(())
}

pub fn close_compact_window(app: &tauri::AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(window) = app.get_window("compact") {
        window.close()?;
    }
    Ok(())
}
