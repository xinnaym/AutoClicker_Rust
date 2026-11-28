use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use eframe::egui;
use rand::rngs::OsRng;

use crate::config::{compute_delay_ms, ClickerConfig};
use crate::input::{send_down, send_up};

pub struct ClickerShared {
    pub config: Mutex<ClickerConfig>,
    pub is_running: AtomicBool,
    pub click_count: AtomicU64,
    pub is_binding_hotkey: AtomicBool,
    pub is_binding_target_key: AtomicBool,
}

impl ClickerShared {
    pub fn new() -> Self {
        Self {
            config: Mutex::new(ClickerConfig::default()),
            is_running: AtomicBool::new(false),
            click_count: AtomicU64::new(0),
            is_binding_hotkey: AtomicBool::new(false),
            is_binding_target_key: AtomicBool::new(false),
        }
    }

    /// Toggles running state; resets counter when starting after reaching `max_clicks`.
    pub fn toggle_running(&self) {
        let was_running = self.is_running.load(Ordering::Acquire);
        if !was_running {
            let max_clicks = self.config.lock().unwrap().max_clicks;
            if max_clicks > 0 && self.click_count.load(Ordering::Relaxed) >= max_clicks {
                self.click_count.store(0, Ordering::Relaxed);
            }
            self.is_running.store(true, Ordering::Release);
        } else {
            self.is_running.store(false, Ordering::Release);
        }
    }
}

pub fn spawn_clicker_thread(shared: Arc<ClickerShared>, ctx: egui::Context) {
    thread::spawn(move || {
        let mut rng = OsRng;
        loop {
            if !shared.is_running.load(Ordering::Acquire) {
                thread::sleep(Duration::from_millis(15));
                continue;
            }

            let cfg = shared.config.lock().unwrap().clone();
            if cfg.max_clicks > 0 && shared.click_count.load(Ordering::Relaxed) >= cfg.max_clicks {
                shared.is_running.store(false, Ordering::Release);
                ctx.request_repaint();
                continue;
            }

            send_down(cfg.target);

            let hold = compute_delay_ms(cfg.hold_ms, cfg.jitter_ms, &mut rng);
            sleep_interruptible(hold, &shared.is_running);

            // Always release the button/key so stopping mid-hold never leaves input stuck.
            send_up(cfg.target);

            let count = shared.click_count.fetch_add(1, Ordering::Relaxed) + 1;
            if cfg.max_clicks > 0 && count >= cfg.max_clicks {
                shared.is_running.store(false, Ordering::Release);
                ctx.request_repaint();
                continue;
            }

            ctx.request_repaint();

            if !shared.is_running.load(Ordering::Acquire) {
                continue;
            }

            let interval = compute_delay_ms(cfg.interval_ms, cfg.jitter_ms, &mut rng);
            sleep_interruptible(interval, &shared.is_running);
        }
    });
}

fn sleep_interruptible(total_ms: u64, is_running: &AtomicBool) {
    if total_ms == 0 {
        return;
    }
    let deadline = Instant::now() + Duration::from_millis(total_ms);
    loop {
        if !is_running.load(Ordering::Acquire) {
            break;
        }
        let now = Instant::now();
        if now >= deadline {
            break;
        }
        let remaining = deadline - now;
        thread::sleep(remaining.min(Duration::from_millis(10)));
    }
}
