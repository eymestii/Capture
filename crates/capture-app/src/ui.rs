use crate::App;
use capture_core::{Cmd, State};
use eframe::egui;
use std::time::Instant;

pub fn draw(app: &mut App, ctx: &egui::Context) {
    egui::CentralPanel::default().show(ctx, |ui| {
        let mut p = app.config.clone();
        let before = p.clone();

        ui.horizontal(|ui| match app.state {
            State::Running => {
                ui.colored_label(egui::Color32::GREEN, "En vivo");
                if ui.button("⏹ Detener").clicked() { let _ = app.tx.send(Cmd::Stop); }
            }
            State::Error => {
                ui.colored_label(egui::Color32::RED, "Error");
                if ui.button("Reintentar").clicked() { start(app); }
            }
            State::Starting => { ui.colored_label(egui::Color32::YELLOW, "Iniciando"); }
            State::Stopped => {
                ui.colored_label(egui::Color32::GRAY, "Detenido");
                if ui.button("Iniciar").clicked() { start(app); }
            }
        });
        if let Some(e) = &app.error { ui.colored_label(egui::Color32::RED, e); }
        ui.separator();

        let mics = app.devices.mics.clone();
        egui::ComboBox::from_label("Micrófono")
            .selected_text(
                mics.iter().find(|d| d.id == p.mic)
                    .map(|d| d.name.clone())
                    .unwrap_or_else(|| p.mic.clone()),
            )
            .show_ui(ui, |ui| {
                for d in &mics { ui.selectable_value(&mut p.mic, d.id.clone(), &d.name); }
            });

        ui.checkbox(&mut p.nvenc, "NVENC (si no, x264)");
        let bitrate = ui.add(egui::Slider::new(&mut p.video_kbps, 500..=20000).text("Bitrate video"));
        if bitrate.changed() { let _ = app.tx.send(Cmd::SetBitrate(p.video_kbps)); }
        ui.add(egui::Slider::new(&mut p.keyframe, 15..=250).text("Keyframe"));
        ui.add(egui::Slider::new(&mut p.audio_kbps, 32..=320).text("Bitrate audio"));
        ui.label("Destino (SRT/RTMP)");
        ui.text_edit_singleline(&mut p.uri);

        if p != before {
            app.config = p.clone();
            app.pending_save = true;
            app.last_change = Instant::now();

            // El bitrate ya se aplicó en caliente; el resto reinicia el directo.
            let mut normalized = p;
            normalized.video_kbps = before.video_kbps;
            if normalized != before { app.pending_apply = true; }
        }
    });
}

fn start(app: &mut App) {
    app.pending_apply = false;
    let _ = app.tx.send(Cmd::Update(app.config.clone()));
    let _ = app.tx.send(Cmd::Start);
}
