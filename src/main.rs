#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod clicker;
mod config;
mod hotkey;
mod input;

use std::sync::Arc;

use eframe::egui;

use crate::app::AutoClickerApp;
use crate::clicker::{spawn_clicker_thread, ClickerShared};
use crate::hotkey::spawn_hotkey_thread;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([380.0, 440.0])
            .with_min_inner_size([340.0, 400.0]),
        ..Default::default()
    };

    let shared = Arc::new(ClickerShared::new());

    eframe::run_native(
        "AutoClicker",
        options,
        Box::new(move |cc| {
            spawn_clicker_thread(Arc::clone(&shared), cc.egui_ctx.clone());
            spawn_hotkey_thread(Arc::clone(&shared), cc.egui_ctx.clone());
            Ok(Box::new(AutoClickerApp::new(shared)))
        }),
    )
}
