use crate::{portal, EngineError};
use capture_core::Config;
use gstreamer::{prelude::*, Bus, ElementFactory, Pipeline, State};
use std::os::fd::IntoRawFd;

pub struct GstPipeline(Pipeline);

impl GstPipeline {
    pub fn new_composite(cfg: &Config) -> Result<Self, EngineError> {
        Self::make(cfg).map_err(|e| { portal::close_portal_session(); e })
    }

    fn make(cfg: &Config) -> Result<Self, EngineError> {
        let (nodes, fd) = portal::open_screens()?;
        if nodes.is_empty() {
            return Err("elige 1 pantalla en el diálogo del portal".into());
        }
        let screen = format!(
            "pipewiresrc fd={} path={} do-timestamp=true always-copy=true keepalive-time=100 \
             ! video/x-raw ! mix.sink_0",
            fd.try_clone()?.into_raw_fd(), nodes[0]
        );
        let cam = if cfg.camera.is_empty() { "/dev/video0" } else { cfg.camera.as_str() };
        let (k, g) = (cfg.video_kbps, cfg.keyframe);
        let venc = if cfg.nvenc && ElementFactory::find("nvh264enc").is_some() {
            format!("nvh264enc name=venc bitrate={k} gop-size={g} repeat-sequence-header=true \
                     rc-mode=cbr zerolatency=true vbv-buffer-size={k} bframes=0")
        } else {
            format!("x264enc name=venc bitrate={k} key-int-max={g} tune=zerolatency speed-preset=ultrafast")
        };
        let dev = match cfg.mic.as_str() {
            "" | "default" => String::new(),
            m => format!("device=\"{m}\""),
        };

        let desc = format!(
            "mpegtsmux name=mux alignment=7 latency=200000000 \
               ! queue max-size-time=200000000 max-size-buffers=0 max-size-bytes=0 \
               ! srtsink uri=\"{uri}\" blocksize=1316 sync=false \
             compositor name=mix sink_0::width=1280 sink_0::height=720 \
               sink_1::ypos=720 sink_1::width=1280 sink_1::height=720 \
               ! video/x-raw,format=NV12,width=1280,height=1440,framerate=30/1 \
               ! {venc} ! h264parse config-interval=-1 ! mux. \
             pulsesrc {dev} latency-time=20000 buffer-time=200000 \
               ! queue ! audioconvert ! audioresample ! audio/x-raw,rate=48000,channels=2 \
               ! avenc_aac bitrate={ab} ! aacparse ! mux. \
                {screen} \
                v4l2src device=\"{cam}\" \
                ! videoconvert ! videoscale ! videorate \
                ! video/x-raw,width=1280,height=720,framerate=30/1 ! mix.sink_1",
            uri = cfg.uri,
            ab = cfg.audio_kbps * 1000,
        );

        let p = gstreamer::parse::launch(&desc)?
            .downcast::<Pipeline>()
            .map_err(|_| "no es un pipeline")?;
        Ok(Self(p))
    }

    pub fn play(&self) -> Result<(), EngineError> {
        self.0.set_state(State::Playing)?;
        Ok(())
    }

    pub fn stop(&self) -> Result<(), EngineError> {
        self.0.set_state(State::Null)?;
        portal::close_portal_session(); 
        Ok(())
    }

    pub fn set_video_bitrate(&self, kbps: u32) -> Result<(), EngineError> {
        self.0.by_name("venc").ok_or("venc no encontrado")?.set_property("bitrate", kbps);
        Ok(())
    }

    pub fn bus(&self) -> Option<Bus> { self.0.bus() }
}

impl Drop for GstPipeline {
    fn drop(&mut self) { let _ = self.0.set_state(State::Null); }
}
