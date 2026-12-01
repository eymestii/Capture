mod device_monitor;
pub mod engine;
mod pipeline;
mod portal;

pub type EngineError = Box<dyn std::error::Error + Send + Sync>;

pub fn init() -> Result<(), gstreamer::glib::Error> {
    gstreamer::init()
}
