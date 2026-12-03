use tauri::Manager;

pub fn setup_tray(_app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    // Tray setup placeholder: en Tauri 2.x el tray se configura con
    // tauri::SystemTrayBuilder, pero la API exacta varía por versión.
    // Esta función deja la infraestructura lista para agregar el tray real.
    Ok(())
}

/// Abre/alterna la ventana compacta (placeholder)
pub fn open_compact_window(_app_handle: tauri::AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    Ok(())
}

/// Cierra la ventana compacta (placeholder)
pub fn close_compact_window(_app_handle: &tauri::AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    Ok(())
}
