// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    #[cfg(target_os = "linux")]
    {
        // Resuelve el fallo de WSLg y entornos Linux virtuales donde WebKitGTK DMA-BUF
        // bloquea la renderización de la ventana ("WARN: COPY MODE" o ventana en blanco).
        if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
            unsafe {
                std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
            }
        }
        if std::env::var_os("GDK_BACKEND").is_none() {
            unsafe {
                std::env::set_var("GDK_BACKEND", "x11");
            }
        }
    }

    app_lib::run();
}
