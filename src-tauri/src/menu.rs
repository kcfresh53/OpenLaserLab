//! The macOS menu bar. Items that need the UI are forwarded to it by id.

use tauri::menu::{Menu, MenuEvent, MenuItem, MenuItemBuilder, Submenu, SubmenuBuilder};
use tauri::{AppHandle, Emitter, Manager, Wry};

const EVENT_NAME: &str = "menu";
const QUIT_ID: &str = "quit";

fn item(app: &AppHandle, id: &str, label: &str, keys: &str) -> tauri::Result<MenuItem<Wry>> {
    let builder: MenuItemBuilder = MenuItemBuilder::with_id(id, label);
    if keys.is_empty() {
        builder.build(app)
    } else {
        builder.accelerator(keys).build(app)
    }
}

pub fn build(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    // A custom Quit goes through the window, so unsaved work can be asked about.
    let application: Submenu<Wry> = SubmenuBuilder::new(app, "OpenLaserLab")
        .about(None)
        .separator()
        .services()
        .separator()
        .hide()
        .hide_others()
        .show_all()
        .separator()
        .item(&item(app, QUIT_ID, "Quit OpenLaserLab", "Cmd+Q")?)
        .build()?;
    let file: Submenu<Wry> = SubmenuBuilder::new(app, "File")
        .item(&item(app, "new", "New Project", "Cmd+N")?)
        .item(&item(app, "open", "Open…", "Cmd+O")?)
        .separator()
        .item(&item(app, "save", "Save", "Cmd+S")?)
        .item(&item(app, "saveAs", "Save As…", "Cmd+Shift+S")?)
        .separator()
        .item(&item(app, "import", "Import Artwork…", "Cmd+I")?)
        .item(&item(app, "export", "Export G-code…", "Cmd+E")?)
        .separator()
        .close_window()
        .build()?;
    let edit: Submenu<Wry> = SubmenuBuilder::new(app, "Edit")
        .item(&item(app, "undo", "Undo", "Cmd+Z")?)
        .item(&item(app, "redo", "Redo", "Cmd+Shift+Z")?)
        .separator()
        .cut()
        .copy()
        .paste()
        .item(&item(app, "duplicate", "Duplicate", "Cmd+D")?)
        .item(&item(app, "delete", "Delete", "")?)
        .separator()
        .item(&item(app, "selectAll", "Select All", "Cmd+A")?)
        .build()?;
    let insert: Submenu<Wry> = SubmenuBuilder::new(app, "Insert")
        .item(&item(app, "addText", "Text…", "")?)
        .item(&item(app, "testGrid", "Material Test Grid…", "")?)
        .build()?;
    let view: Submenu<Wry> = SubmenuBuilder::new(app, "View")
        .item(&item(app, "viewPrepare", "Prepare", "Cmd+1")?)
        .item(&item(app, "viewPreview", "Preview", "Cmd+2")?)
        .item(&item(app, "viewDevice", "Device", "Cmd+3")?)
        .separator()
        .item(&item(app, "zoomIn", "Zoom In", "Cmd+=")?)
        .item(&item(app, "zoomOut", "Zoom Out", "Cmd+-")?)
        .item(&item(app, "fit", "Fit Bed", "Cmd+0")?)
        .separator()
        .fullscreen()
        .build()?;
    let window: Submenu<Wry> = SubmenuBuilder::new(app, "Window")
        .minimize()
        .maximize()
        .build()?;
    let help: Submenu<Wry> = SubmenuBuilder::new(app, "Help")
        .item(&item(app, "shortcuts", "Keyboard Shortcuts", "")?)
        .build()?;
    Menu::with_items(
        app,
        &[&application, &file, &edit, &insert, &view, &window, &help],
    )
}

pub fn handle(app: &AppHandle, event: MenuEvent) {
    let id: &str = event.id().0.as_str();
    if id == QUIT_ID {
        match app.get_webview_window("main") {
            // Closing asks the UI first; closing the only window ends the app.
            Some(window) if window.close().is_ok() => {}
            _ => app.exit(0),
        }
    } else {
        // A closed window is the only way this fails, and then nobody is listening.
        let _ = app.emit(EVENT_NAME, id);
    }
}
