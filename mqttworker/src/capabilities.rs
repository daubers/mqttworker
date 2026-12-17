use mqttworker_api::CapabilitiesMessage;
use sysinfo::{Gpus, System};

/// Inspect the host and build the capabilities announcement for this worker.
pub fn collect_capabilities(worker_id: String) -> CapabilitiesMessage {
    // "new_all" ensures that all lists of CPUs and processes are filled.
    let mut sys = match System::new_all() {
        Ok(system) => system,
        Err(_) => panic!("System is not readable"),
    };
    sys.refresh_all();
    let gpus = match Gpus::new_with_refreshed_list() {
        Ok(gpus) => {
            let mut all_gpus: Vec<String> = Vec::new();
            for gpu in gpus.iter() {
                match gpu.model() {
                    Some(gpu) => {all_gpus.push(gpu.to_string());}
                    None => {}
                }
            }
            Some(all_gpus)
        },
        Err(_) => None,
    };
    CapabilitiesMessage::new(
        worker_id,
        sys.total_memory(),
        sys.cpus().len() as u32,
        std::env::consts::ARCH.to_string(),
        gpus,
    )
}
