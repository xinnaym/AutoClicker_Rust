use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use eframe::egui;

use crate::clicker::ClickerShared;
use crate::config::InputTarget;
use crate::input::{detect_pressed_vk, is_key_pressed};

pub fn spawn_hotkey_thread(shared: Arc<ClickerShared>, ctx: egui::Context) {
    thread::spawn(move || {
        let mut was_pressed = false;
        loop {
            thread::sleep(Duration::from_millis(15));

            if shared.is_binding_hotkey.load(Ordering::Acquire) {
                if let Some(vk) = detect_pressed_vk() {
                    shared.config.lock().unwrap().hotkey_vk = vk;
                    shared.is_binding_hotkey.store(false, Ordering::Release);
                    was_pressed = true;
                    ctx.request_repaint();
                }
                continue;
            }

            if shared.is_binding_target_key.load(Ordering::Acquire) {
                if let Some(vk) = detect_pressed_vk() {
                    shared.config.lock().unwrap().target = InputTarget::Keyboard(vk);
                    shared.is_binding_target_key.store(false, Ordering::Release);
                    ctx.request_repaint();
                }
                continue;
            }

            let hotkey_vk = shared.config.lock().unwrap().hotkey_vk;
            let pressed = is_key_pressed(hotkey_vk);

            if pressed && !was_pressed {
                shared.toggle_running();
                ctx.request_repaint();
            }
            was_pressed = pressed;
        }
    });
}
