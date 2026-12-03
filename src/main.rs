#![cfg_attr(not(test), windows_subsystem = "windows")]

extern crate libui;

use libui::controls::*;
use libui::prelude::*;

mod config;
mod core;

fn main() {
    let ui = UI::init().expect("Failed to initialize UI");

    let mut window = create_main_window(&ui);

    window.show();
    ui.main();
}

fn create_main_window(ui: &UI) -> Window {
    let mut window = Window::new(ui, "Hello World", 300, 200, WindowType::NoMenubar);

    let mut container = VerticalBox::new();
    container.append(Label::new("Hello, World!"), LayoutStrategy::Compact);

    window.set_child(container);

    window
}
