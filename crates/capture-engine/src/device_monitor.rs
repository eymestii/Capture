use capture_core::{Device, Devices};
use gstreamer::prelude::*;

pub fn enumerate() -> Devices {
    let monitor = gstreamer::DeviceMonitor::new();
    monitor.add_filter(Some("Audio/Source"), None);
    let _ = monitor.start();

    let mut mics = vec![Device { id: "default".into(), name: "Micrófono por defecto".into() }];

    for d in monitor.devices() {
        let name = d.display_name().to_string();
        let id = d
            .properties()
            .and_then(|p| p.get::<String>("node.name").ok())
            .unwrap_or_else(|| name.clone());

        if id.ends_with(".monitor") || name.to_lowercase().contains("monitor") {
            continue;
        }
        if mics.iter().any(|m| m.id == id) {
            continue;
        }
        mics.push(Device { id, name });
    }

    monitor.stop();
    Devices { cameras: vec![], mics }
}
