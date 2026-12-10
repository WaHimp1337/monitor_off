#![windows_subsystem = "windows"]

use eframe::egui;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::{SendMessageW, SC_MONITORPOWER, WM_SYSCOMMAND};

fn turn_monitor_off() {
    unsafe {
        SendMessageW(
            0xffffusize as HWND,
            WM_SYSCOMMAND,
            SC_MONITORPOWER as usize,
            2,
        );
    }
}

struct MonitorApp {
    message: String,
}

impl Default for MonitorApp {
    fn default() -> Self {
        Self {
            message: "Ready".to_string(),
        }
    }
}

impl eframe::App for MonitorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(egui::Color32::from_rgb(18, 22, 30)))
            .show(ctx, |ui| {
                ui.add_space(12.0);

                ui.horizontal(|ui| {
                    ui.add_space(18.0);
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new("MOONROCK")
                                .size(13.0)
                                .strong()
                                .color(egui::Color32::from_rgb(110, 170, 255)),
                        );
                        ui.label(
                            egui::RichText::new("Screen control")
                                .size(25.0)
                                .strong()
                                .color(egui::Color32::from_rgb(238, 242, 248)),
                        );
                    });
                });

                ui.add_space(24.0);

                egui::Frame::none()
                    .fill(egui::Color32::from_rgb(29, 35, 46))
                    .rounding(egui::Rounding::same(18.0))
                    .inner_margin(egui::Margin::same(24.0))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());

                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("●")
                                    .size(12.0)
                                    .color(egui::Color32::from_rgb(90, 210, 150)),
                            );
                            ui.label(
                                egui::RichText::new(&self.message)
                                    .size(14.0)
                                    .color(egui::Color32::from_rgb(190, 200, 215)),
                            );
                        });

                        ui.add_space(14.0);

                        ui.label(
                            egui::RichText::new("Turn off the monitor")
                                .size(21.0)
                                .strong()
                                .color(egui::Color32::WHITE),
                        );

                        ui.add_space(8.0);

                        ui.label(
                            egui::RichText::new(
                                "The screen will turn off. Move the mouse or press any key \
                                 to turn it on again.",
                            )
                            .size(14.0)
                            .color(egui::Color32::from_rgb(155, 167, 185)),
                        );

                        ui.add_space(22.0);

                        let button = egui::Button::new(
                            egui::RichText::new("⏻   Turn off screen")
                                .size(17.0)
                                .strong()
                                .color(egui::Color32::WHITE),
                        )
                        .fill(egui::Color32::from_rgb(48, 115, 220))
                        .rounding(egui::Rounding::same(12.0))
                        .min_size(egui::vec2(ui.available_width(), 54.0));

                        if ui.add(button).clicked() {
                            turn_monitor_off();
                            self.message = "Power-off command sent".to_string();
                        }

                        ui.add_space(12.0);

                        ui.label(
                            egui::RichText::new("Uses the standard Windows command")
                                .size(12.0)
                                .color(egui::Color32::from_rgb(110, 122, 140)),
                        );
                    });

                ui.add_space(16.0);

                ui.horizontal(|ui| {
                    ui.add_space(22.0);
                    ui.label(
                        egui::RichText::new("MOONROCK  •  Windows")
                            .size(11.0)
                            .color(egui::Color32::from_rgb(100, 111, 128)),
                    );
                });
            });
    }
}

fn main() -> eframe::Result<()> {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/jirniy_smoke.png"))
        .expect("embedded project icon must be a valid PNG");

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([480.0, 340.0])
            .with_min_inner_size([440.0, 320.0])
            .with_resizable(false)
            .with_icon(icon),
        ..Default::default()
    };

    eframe::run_native(
        "Monitor Off",
        options,
        Box::new(|_cc| Ok(Box::new(MonitorApp::default()))),
    )
}
