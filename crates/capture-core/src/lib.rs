use serde::{Deserialize, Serialize};

pub const FPS: u32 = 30;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Config {
    pub camera: String,
    pub mic: String,
    pub nvenc: bool,
    pub video_kbps: u32,
    pub keyframe: u32,
    pub audio_kbps: u32,
    pub uri: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            camera: String::new(), 
            mic: "default".into(),
            nvenc: true,
            video_kbps: 2400,
            keyframe: FPS * 2,
            audio_kbps: 96,
            uri: "srt://109.123.252.126:9000?mode=caller&streamid=default/app/live&latency=1200".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Device { pub id: String, pub name: String }

#[derive(Debug, Clone, Default)]
pub struct Devices { pub cameras: Vec<Device>, pub mics: Vec<Device> }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State { Stopped, Starting, Running, Error }

#[derive(Debug, Clone)]
pub enum Cmd {
    Start,
    Stop,
    SetBitrate(u32),
    Update(Config),
    Refresh,
}

#[derive(Debug, Clone)]
pub enum Event {
    State(State),
    Error(String),
    Devices(Devices),
}
