use serde::{Deserialize, Serialize};
use crate::{MessageType};
use time::{PrimitiveDateTime, UtcDateTime};

// Keeps the wire format an ISO-8601 string without offset (as chrono's NaiveDateTime did).
time::serde::format_description!(
    last_seen_format,
    PrimitiveDateTime,
    "[year]-[month]-[day]T[hour]:[minute]:[second].[subsecond]"
);

/// Current UTC time as a timezone-less timestamp, matching the DB `Timestamp` column.
pub fn now_primitive() -> PrimitiveDateTime {
    let now = time::OffsetDateTime::now_utc();
    PrimitiveDateTime::new(now.date(), now.time())
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Worker {
    pub name: String,
    pub last_seen: Option<UtcDateTime>,
    pub cpus: Option<u32>,
    pub ram: Option<u64>,
    pub disk: Option<f64>,
    pub gpu: Option<Option<Vec<String>>>,
    pub tags: Option<serde_json::Value>,
    pub available: bool,
}
pub trait FromMessage {
    fn from_message(message: MessageType) -> Option<Worker>;
}

impl FromMessage for Worker {
    fn from_message(message: MessageType) -> Option<Worker> {
        match message {
            MessageType::Capabilities(message) => {
                Some(Worker {
                    name: message.message_config.worker_id,
                    last_seen: Some(UtcDateTime::now()),
                    cpus: Some(message.num_cores),
                    ram: Some(message.available_memory),
                    disk: None,
                    gpu: Some(message.gpus),
                    tags: None,
                    available: true,
                })
            }
            MessageType::Announcement(message) => {
                Some(Worker {
                    name: message.message_config.worker_id,
                    last_seen: Some(UtcDateTime::now()),
                    cpus: None,
                    ram: None,
                    disk: None,
                    gpu: None,
                    tags: None,
                    available: false,
                })
            }
            _ => {None}
        }


    }
}