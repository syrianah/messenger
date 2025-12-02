use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem, Submenu},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager, WebviewUrl, WebviewWindowBuilder, Wry,
};

// Tauri commands for controlling the webview
#[tauri::command]
fn navigate_back(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("messenger") {
        window
            .eval("window.history.back()")
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn navigate_forward(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("messenger") {
        window
            .eval("window.history.forward()")
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn reload_page(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("messenger") {
        window
            .eval("window.location.reload()")
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn open_devtools(app: AppHandle) -> Result<(), String> {
    #[cfg(debug_assertions)]
    {
        if let Some(window) = app.get_webview_window("messenger") {
            window.open_devtools();
        }
    }
    Ok(())
}

#[tauri::command]
fn reset_session(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("messenger") {
        // Clear cookies and reload
        window
            .eval(
                r#"
            // Clear localStorage and sessionStorage
            localStorage.clear();
            sessionStorage.clear();
            
            // Reload to messenger login
            window.location.href = 'https://www.messenger.com/';
        "#,
            )
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn set_badge_count(app: AppHandle, count: u32) -> Result<(), String> {
    if let Some(tray) = app.tray_by_id("main-tray") {
        let title = if count > 0 {
            format!("Messenger ({})", count)
        } else {
            "Messenger".to_string()
        };
        tray.set_tooltip(Some(&title))
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn setup_tray(app: &AppHandle<Wry>) -> Result<(), Box<dyn std::error::Error>> {
    let show_i = MenuItem::with_id(app, "show", "Show Messenger", true, None::<&str>)?;
    let reset_i = MenuItem::with_id(app, "reset", "Reset Session", true, None::<&str>)?;
    let quit_i = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show_i, &reset_i, &quit_i])?;

    let _tray = TrayIconBuilder::new()
        .menu(&menu)
        .icon(app.default_window_icon().unwrap().clone())
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => {
                if let Some(window) = app.get_webview_window("messenger") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
            "reset" => {
                if let Some(window) = app.get_webview_window("messenger") {
                    let _ = window.eval(
                        r#"
                        if (confirm("Are you sure you want to reset your session? You will be logged out.")) {
                            localStorage.clear();
                            sessionStorage.clear();
                            window.location.href = 'https://www.messenger.com/';
                        }
                        "#,
                    );
                }
            }
            "quit" => {
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                if let Some(window) = app.get_webview_window("messenger") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
        })
        .build(app)?;

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec![]),
        ))
        .plugin(tauri_plugin_clipboard_manager::init())
        .invoke_handler(tauri::generate_handler![
            navigate_back,
            navigate_forward,
            reload_page,
            open_devtools,
            reset_session,
            set_badge_count,
        ])
        .setup(|app| {
            // Setup tray icon
            setup_tray(&app.handle())?;

            // Setup application menu
            let reload_i = MenuItem::with_id(app, "reload", "Reload", true, Some("CmdOrCtrl+R"))?;
            let devtools_i = MenuItem::with_id(app, "devtools", "Toggle DevTools", true, Some("CmdOrCtrl+Shift+I"))?;
            let reset_i = MenuItem::with_id(app, "reset_menu", "Reset Session", true, None::<&str>)?;
            
            let view_menu = Submenu::with_items(
                app,
                "View",
                true,
                &[&reload_i, &devtools_i, &reset_i],
            )?;
            
            let menu = Menu::with_items(
                app,
                &[
                    &PredefinedMenuItem::about(app, None, None)?,
                    &view_menu,
                    &PredefinedMenuItem::quit(app, None)?,
                ],
            )?;
            
            app.set_menu(menu)?;
            app.on_menu_event(move |app, event| {
                match event.id().as_ref() {
                    "reload" => {
                        if let Some(window) = app.get_webview_window("messenger") {
                            let _ = window.eval("window.location.reload()");
                        }
                    }
                    "devtools" => {
                        #[cfg(debug_assertions)]
                        {
                            if let Some(window) = app.get_webview_window("messenger") {
                                window.open_devtools();
                            }
                        }
                    }
                    "reset_menu" => {
                        if let Some(window) = app.get_webview_window("messenger") {
                            let _ = window.eval(
                                r#"
                                if (confirm("Are you sure you want to reset your session? You will be logged out.")) {
                                    localStorage.clear();
                                    sessionStorage.clear();
                                    window.location.href = 'https://www.messenger.com/';
                                }
                                "#,
                            );
                        }
                    }
                    _ => {}
                }
            });

            // Close the default window if it exists
            if let Some(window) = app.get_webview_window("main") {
                window.close()?;
            }

            // Create messenger webview window
            let _messenger_window = WebviewWindowBuilder::new(
                app,
                "messenger",
                WebviewUrl::External("https://www.messenger.com/".parse()?),
            )
            .title("Messenger")
            .inner_size(1024.0, 700.0)
            .min_inner_size(800.0, 600.0)
            .user_agent("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36")
            .build()?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
