use crate::{config::Config, status::SharedStatus};

use eframe::egui;

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

pub struct App {
    config: Config,
    status: SharedStatus,
    auto_accept: Arc<AtomicBool>,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            self.title_bar(ui);

            ui.separator();

            self.connection_status(ui);
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_secs(1));

            if ui
                .checkbox(&mut self.config.auto_accept, "Enabled")
                .changed()
            {
                self.on_toggle()
            }
        });
    }
}

impl App {
    pub fn new(config: Config, status: SharedStatus, auto_accept: Arc<AtomicBool>) -> Self {
        Self {
            config,
            status,
            auto_accept,
        }
    }

    fn title_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.heading("Auto Accepter");

            let bg = ui.interact(
                ui.max_rect(),
                ui.scope_id().with("drag"),
                egui::Sense::drag(),
            );
            if bg.drag_started() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("×").clicked() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
        });
    }

    fn connection_status(&mut self, ui: &mut egui::Ui) {
        let status = self.status.lock().unwrap().clone();

        if status.connected {
            ui.colored_label(egui::Color32::GRAY, "Connected");
        } else {
            ui.colored_label(egui::Color32::GRAY, "Not Connected");
        }

        let phase = status.phase.as_deref().unwrap_or("-");
        ui.label(format!("Phase: {phase}"));
    }

    fn on_toggle(&mut self) {
        self.auto_accept
            .store(self.config.auto_accept, Ordering::Relaxed);

        if let Err(e) = self.config.save() {
            eprintln!("failed to save config: {e}");
        }
    }
}
