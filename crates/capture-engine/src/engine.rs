use crate::{device_monitor, pipeline::GstPipeline};
use capture_core::{Cmd, Config, Event, State};
use crossbeam_channel::{unbounded, Receiver, Sender};
use gstreamer::{BusSyncReply, MessageView};

pub fn spawn() -> (Sender<Cmd>, Receiver<Event>) {
    let (tx, rx) = unbounded();
    let (ev_tx, ev_rx) = unbounded();
    std::thread::spawn(move || run(rx, ev_tx));
    (tx, ev_rx)
}

fn build(cfg: &Config, tx: Sender<Event>) -> Result<GstPipeline, String> {
    let p = GstPipeline::new_composite(cfg).map_err(|e| e.to_string())?;
    if let Some(bus) = p.bus() {
        bus.set_sync_handler(move |_, m| {
            match m.view() {
                MessageView::Error(e) => {
                    let _ = tx.send(Event::Error(format!("{}: {}", e.error(), e.debug().unwrap_or_default())));
                    let _ = tx.send(Event::State(State::Error));
                }
                MessageView::Eos(_) => { let _ = tx.send(Event::State(State::Stopped)); }
                _ => {}
            }
            BusSyncReply::Drop
        });
    }
    p.play().map_err(|e| { let _ = p.stop(); e.to_string() })?;
    Ok(p)
}

fn run(rx: Receiver<Cmd>, tx: Sender<Event>) {
    let send = |e| { let _ = tx.send(e); };
    let mut pipe: Option<GstPipeline> = None;
    let mut cfg = Config::default();
    send(Event::Devices(device_monitor::enumerate()));

    for cmd in rx {
        match cmd {
            Cmd::Update(c) => {
                cfg = c;
                if pipe.is_some() {
                    if let Some(p) = pipe.take() { let _ = p.stop(); }
                    send(Event::State(State::Starting));
                    pipe = match build(&cfg, tx.clone()) {
                        Ok(p) => { send(Event::State(State::Running)); Some(p) }
                        Err(e) => { send(Event::Error(e)); send(Event::State(State::Error)); None }
                    };
                }
            }
            Cmd::Start => {
                if let Some(p) = pipe.take() { let _ = p.stop(); }
                send(Event::State(State::Starting));
                pipe = match build(&cfg, tx.clone()) {
                    Ok(p) => { send(Event::State(State::Running)); Some(p) }
                    Err(e) => { send(Event::Error(e)); send(Event::State(State::Error)); None }
                };
            }
            Cmd::Stop => {
                if let Some(p) = pipe.take() { let _ = p.stop(); }
                send(Event::State(State::Stopped));
            }
            Cmd::SetBitrate(k) => { if let Some(p) = &pipe { let _ = p.set_video_bitrate(k); } }
            Cmd::Refresh => send(Event::Devices(device_monitor::enumerate())),
        }
    }
    if let Some(p) = pipe { let _ = p.stop(); }
}
