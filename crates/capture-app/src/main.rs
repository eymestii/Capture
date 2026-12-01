mod config;
mod ui;

use capture_core::{Cmd, Config, Devices, Event, State};
use crossbeam_channel::{Receiver, Sender};
use eframe::egui;
use std::time::{Duration, Instant};

fn main() -> eframe::Result<()> {
    if let Err(e) = capture_engine::init() {
        eprintln!("No se pudo inicializar GStreamer: {e}");
        std::process::exit(1);
    }
    let (tx, rx) = capture_engine::engine::spawn();
    let app = App::new(config::load(), tx, rx);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([720.0, 620.0]),
        ..Default::default()
    };
    eframe::run_native("Capture", options, Box::new(|_cc| Ok(Box::new(app))))
}

pub struct App {
    pub config: Config,
    pub tx: Sender<Cmd>,
    pub rx: Receiver<Event>,
    pub devices: Devices,
    pub state: State,
    pub error: Option<String>,
    pub pending_save: bool,
    pub pending_apply: bool,
    pub last_change: Instant,
}

impl App {
    fn new(config: Config, tx: Sender<Cmd>, rx: Receiver<Event>) -> Self {
        let _ = tx.send(Cmd::Update(config.clone()));
        Self {
            config,
            tx,
            rx,
            devices: Devices::default(),
            state: State::Stopped,
            error: None,
            pending_save: false,
            pending_apply: false,
            last_change: Instant::now(),
        }
    }

    fn drain_events(&mut self) {
        for ev in self.rx.try_iter() {
            match ev {
                Event::State(s) => {
                    self.state = s;
                    if s != State::Error { self.error = None; }
                }
                Event::Error(e) => self.error = Some(e),
                Event::Devices(d) => self.devices = d,
            }
        }
    }

    fn flush_changes(&mut self) {
        if !(self.pending_save || self.pending_apply) { return; }
        if self.last_change.elapsed() < Duration::from_millis(500) { return; }
        if self.pending_save {
            config::save(&self.config);
            self.pending_save = false;
        }
        if self.pending_apply {
            let _ = self.tx.send(Cmd::Update(self.config.clone()));
            self.pending_apply = false;
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.drain_events();
        self.flush_changes();
        ui::draw(self, ctx);
        ctx.request_repaint_after(Duration::from_millis(250));
    }
}

impl Drop for App {
    fn drop(&mut self) { config::save(&self.config); }
}
