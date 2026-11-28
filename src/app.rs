use std::sync::atomic::Ordering;
use std::sync::Arc;

use eframe::egui;

use crate::clicker::ClickerShared;
use crate::config::{estimated_cps, InputTarget, MouseButton};
use crate::input::{vk_name, COMMON_KEYS};

pub struct AutoClickerApp {
    shared: Arc<ClickerShared>,
}

impl AutoClickerApp {
    pub fn new(shared: Arc<ClickerShared>) -> Self {
        Self { shared }
    }
}

impl eframe::App for AutoClickerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let is_running = self.shared.is_running.load(Ordering::Acquire);
        let click_count = self.shared.click_count.load(Ordering::Relaxed);
        let is_binding_hotkey = self.shared.is_binding_hotkey.load(Ordering::Acquire);
        let is_binding_target_key = self.shared.is_binding_target_key.load(Ordering::Acquire);

        let mut cfg = self.shared.config.lock().unwrap().clone();
        let mut cfg_changed = false;

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("AutoClicker");
            ui.add_space(6.0);

            // Status & Start/Stop bar
            ui.group(|ui| {
                ui.horizontal(|ui| {
                    let (status_text, status_color) = if is_running {
                        ("АКТИВЕН", egui::Color32::from_rgb(70, 200, 100))
                    } else {
                        ("ОСТАНОВЛЕН", egui::Color32::from_rgb(160, 160, 160))
                    };
                    ui.colored_label(status_color, egui::RichText::new(status_text).strong());
                    ui.separator();
                    ui.label(format!("Кликов: {click_count}"));
                    if ui.small_button("Сброс").clicked() {
                        self.shared.click_count.store(0, Ordering::Relaxed);
                    }
                });

                ui.add_space(6.0);
                let btn_label = if is_running {
                    format!("Стоп ({})", vk_name(cfg.hotkey_vk))
                } else {
                    format!("Старт ({})", vk_name(cfg.hotkey_vk))
                };
                if ui
                    .add_sized([ui.available_width(), 32.0], egui::Button::new(btn_label))
                    .clicked()
                {
                    self.shared.toggle_running();
                }
            });

            ui.add_space(8.0);

            // Target selection (Mouse / Keyboard)
            ui.group(|ui| {
                ui.label(egui::RichText::new("Кнопка").strong());
                ui.horizontal(|ui| {
                    let is_mouse = matches!(cfg.target, InputTarget::Mouse(_));
                    if ui.selectable_label(is_mouse, "Мышь").clicked() && !is_mouse {
                        cfg.target = InputTarget::Mouse(MouseButton::Left);
                        cfg_changed = true;
                    }
                    if ui.selectable_label(!is_mouse, "Клавиатура").clicked() && is_mouse {
                        cfg.target = InputTarget::Keyboard(0x20); // Space
                        cfg_changed = true;
                    }
                });

                ui.add_space(4.0);
                match cfg.target {
                    InputTarget::Mouse(mut btn) => {
                        egui::ComboBox::from_label("Кнопка мыши")
                            .selected_text(btn.label())
                            .show_ui(ui, |ui| {
                                for candidate in MouseButton::ALL {
                                    if ui
                                        .selectable_value(&mut btn, candidate, candidate.label())
                                        .clicked()
                                    {
                                        cfg.target = InputTarget::Mouse(btn);
                                        cfg_changed = true;
                                    }
                                }
                            });
                    }
                    InputTarget::Keyboard(mut vk) => {
                        ui.horizontal(|ui| {
                            egui::ComboBox::from_label("Клавиша")
                                .selected_text(vk_name(vk))
                                .show_ui(ui, |ui| {
                                    for &(code, name) in COMMON_KEYS {
                                        if ui.selectable_value(&mut vk, code, name).clicked() {
                                            cfg.target = InputTarget::Keyboard(vk);
                                            cfg_changed = true;
                                        }
                                    }
                                });

                            let bind_text = if is_binding_target_key {
                                "Нажмите клавишу..."
                            } else {
                                "Захватить"
                            };
                            if ui.button(bind_text).clicked() {
                                self.shared
                                    .is_binding_target_key
                                    .store(!is_binding_target_key, Ordering::Release);
                            }
                        });
                    }
                }
            });

            ui.add_space(8.0);

            // Timings section
            ui.group(|ui| {
                ui.label(egui::RichText::new("Тайминги и лимиты").strong());
                egui::Grid::new("timings_grid")
                    .num_columns(2)
                    .spacing([12.0, 6.0])
                    .show(ui, |ui| {
                        ui.label("Время удержания (мс):");
                        if ui
                            .add(egui::DragValue::new(&mut cfg.hold_ms).range(0..=60_000))
                            .changed()
                        {
                            cfg_changed = true;
                        }
                        ui.end_row();

                        ui.label("Интервал клика (мс):");
                        if ui
                            .add(egui::DragValue::new(&mut cfg.interval_ms).range(0..=600_000))
                            .changed()
                        {
                            cfg_changed = true;
                        }
                        ui.end_row();

                        ui.label("Разброс jitter (±мс):");
                        if ui
                            .add(egui::DragValue::new(&mut cfg.jitter_ms).range(0..=10_000))
                            .changed()
                        {
                            cfg_changed = true;
                        }
                        ui.end_row();

                        ui.label("Лимит кликов (0 = ∞):");
                        if ui
                            .add(egui::DragValue::new(&mut cfg.max_clicks).range(0..=1_000_000))
                            .changed()
                        {
                            cfg_changed = true;
                        }
                        ui.end_row();
                    });

                ui.add_space(4.0);
                let cps = estimated_cps(cfg.hold_ms, cfg.interval_ms);
                ui.weak(format!("Расчётная скорость: {cps:.2} CPS"));
            });

            ui.add_space(8.0);

            // Global Hotkey section
            ui.group(|ui| {
                ui.label(egui::RichText::new("Глобальная горячая клавиша").strong());
                ui.horizontal(|ui| {
                    ui.label(format!("Старт / Стоп: {}", vk_name(cfg.hotkey_vk)));
                    let text = if is_binding_hotkey {
                        "Нажмите любую клавишу..."
                    } else {
                        "Назначить"
                    };
                    if ui.button(text).clicked() {
                        self.shared
                            .is_binding_hotkey
                            .store(!is_binding_hotkey, Ordering::Release);
                    }
                });
            });
        });

        if cfg_changed {
            *self.shared.config.lock().unwrap() = cfg;
        }
    }
}
