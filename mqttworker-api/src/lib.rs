//! Wire types owned by the `mqttworker` module: everything a worker publishes
//! or subscribes to. Wire types hold data only; anything that needs a live MQTT
//! client or the host system lives in `mqttworker` itself.
use mqtt_common::envelope::{Message, MessageConfig, MessageDirection};
use mqtt_common::publish::MqttMessage;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const CAPABILITIES_TOPIC: &str = "/workers/capabilities";
pub const ANNOUNCEMENTS_TOPIC: &str = "/workers/announcements";
pub const REQUEST_TOPIC: &str = "/workers/request";
pub const START_JOB_CHANNEL: &str = "/workers/{workerId}/startjob";

#[cfg(feature = "asyncapi")]
pub mod asyncapi;
pub mod worker;

/// Topic a given worker listens on for start-job commands.
pub fn start_job_topic(target_worker_id: &str) -> String {
    START_JOB_CHANNEL.replace("{workerId}", target_worker_id)
}

#[derive(Serialize, Deserialize, Debug, JsonSchema)]
#[cfg_attr(feature = "asyncapi", derive(asyncapi_rust::ToAsyncApiMessage))]
#[cfg_attr(feature = "asyncapi", asyncapi(mqtt(content_type = "application/json", binding_version = "0.2.0")))]
pub struct CapabilitiesMessage {
    pub message_config: Message,
    pub available_memory: u64,
    pub num_cores: u32,
    pub architecture: String,
    pub gpus: Option<Vec<String>>,
}

impl CapabilitiesMessage {
    pub fn new(worker_id: String, available_memory: u64, num_cores: u32, architecture: String, gpus: Option<Vec<String>>) -> Self {
        CapabilitiesMessage {
            message_config: Message {
                worker_id,
                direction: MessageDirection::Broadcast,
                message_type: "capabilities".to_string(),
                topic: CAPABILITIES_TOPIC.to_string(),
                msg_id: Some(Uuid::new_v4()),
            },
            available_memory,
            num_cores,
            architecture,
            gpus,
        }
    }
}

impl MessageConfig for CapabilitiesMessage {
    fn message_config(&self) -> &Message {
        &self.message_config
    }
}
impl MqttMessage for CapabilitiesMessage {
    const CHANNEL: &'static str = CAPABILITIES_TOPIC;
}

#[derive(Serialize, Deserialize, Debug, JsonSchema)]
pub enum WorkerAnnouncementType {
    Online,
    ShutdownUnexpected,
    ShutdownExpected,
}

#[derive(Serialize, Deserialize, Debug, JsonSchema)]
#[cfg_attr(feature = "asyncapi", derive(asyncapi_rust::ToAsyncApiMessage))]
#[cfg_attr(feature = "asyncapi", asyncapi(mqtt(content_type = "application/json", binding_version = "0.2.0")))]
pub struct WorkerAnnouncement {
    pub message_config: Message,
    pub broadcast_interval: Option<u64>,
    pub announcement_type: WorkerAnnouncementType,
}

impl WorkerAnnouncement {
    pub fn new(worker_id: String, announcement_type: WorkerAnnouncementType, broadcast_interval: Option<u64>) -> Self {
        WorkerAnnouncement {
            message_config: Message {
                worker_id,
                direction: MessageDirection::Broadcast,
                message_type: "worker_announcement".to_string(),
                topic: ANNOUNCEMENTS_TOPIC.to_string(),
                msg_id: Some(Uuid::new_v4()),
            },
            broadcast_interval,
            announcement_type,
        }
    }
}

impl MessageConfig for WorkerAnnouncement {
    fn message_config(&self) -> &Message {
        &self.message_config
    }
}
impl MqttMessage for WorkerAnnouncement {
    const CHANNEL: &'static str = ANNOUNCEMENTS_TOPIC;
}

#[derive(Serialize, Deserialize, Debug, JsonSchema)]
pub struct WorkerRequestRunJob {}

#[derive(Serialize, Deserialize, Debug, JsonSchema)]
pub struct WorkerRequestJobStatus {
    job_id: Uuid,
}

#[derive(Serialize, Deserialize, Debug, JsonSchema)]
pub struct WorkerRequestShutdown {}

#[derive(Serialize, Deserialize, Debug, JsonSchema)]
pub enum WorkerRequestQueryType {
    RunJob(WorkerRequestRunJob),
    JobStatus(WorkerRequestJobStatus),
    Shutdown(WorkerRequestShutdown),
}

#[derive(Serialize, Deserialize, Debug, JsonSchema)]
#[cfg_attr(feature = "asyncapi", derive(asyncapi_rust::ToAsyncApiMessage))]
#[cfg_attr(feature = "asyncapi", asyncapi(mqtt(content_type = "application/json", binding_version = "0.2.0")))]
pub struct WorkerRequestQuery {
    pub message_config: Message,
    pub query_type: WorkerRequestQueryType,
}

impl MessageConfig for WorkerRequestQuery {
    fn message_config(&self) -> &Message {
        &self.message_config
    }
}
impl MqttMessage for WorkerRequestQuery {
    const CHANNEL: &'static str = REQUEST_TOPIC;
}

#[derive(Serialize, Deserialize, Debug, JsonSchema)]
#[cfg_attr(feature = "asyncapi", derive(asyncapi_rust::ToAsyncApiMessage))]
#[cfg_attr(feature = "asyncapi", asyncapi(mqtt(content_type = "application/json", binding_version = "0.2.0")))]
pub struct WorkerRequestMessage {
    pub message_config: Message,
    pub query: String,
}

impl WorkerRequestMessage {
    pub fn new(worker_id: String, msg_id: Uuid, query: String) -> Self {
        WorkerRequestMessage {
            message_config: Message {
                direction: MessageDirection::Request,
                worker_id,
                message_type: "".to_string(),
                topic: REQUEST_TOPIC.to_string(),
                msg_id: Some(msg_id),
            },
            query,
        }
    }
}

impl MessageConfig for WorkerRequestMessage {
    fn message_config(&self) -> &Message {
        &self.message_config
    }
}
impl MqttMessage for WorkerRequestMessage {
    const CHANNEL: &'static str = REQUEST_TOPIC;
}

#[derive(Serialize, Deserialize, Debug, JsonSchema)]
#[cfg_attr(feature = "asyncapi", derive(asyncapi_rust::ToAsyncApiMessage))]
#[cfg_attr(feature = "asyncapi", asyncapi(mqtt(content_type = "application/json", binding_version = "0.2.0")))]
pub struct WorkerStartJobMessage {
    pub message_config: Message,
    pub workflow: String,
    pub target_worker_id: String,
}

impl WorkerStartJobMessage {
    pub fn new(worker_id: String, target_worker_id: String, msg_id: Uuid, workflow: String) -> Self {
        WorkerStartJobMessage {
            message_config: Message {
                direction: MessageDirection::Request,
                worker_id,
                message_type: "".to_string(),
                topic: start_job_topic(&target_worker_id),
                msg_id: Some(msg_id),
            },
            target_worker_id,
            workflow,
        }
    }
}

impl MessageConfig for WorkerStartJobMessage {
    fn message_config(&self) -> &Message {
        &self.message_config
    }
}
impl MqttMessage for WorkerStartJobMessage {
    const CHANNEL: &'static str = START_JOB_CHANNEL;
}

#[derive(Debug)]
pub enum MessageType {
    Capabilities(CapabilitiesMessage),
    Announcement(WorkerAnnouncement),
    WorkerRequest(WorkerRequestMessage),
    WorkerStartJob(WorkerStartJobMessage),
}

/// Decode a raw MQTT message by topic. Returns `None` for unknown topics.
/// Panics on a malformed payload for a known topic (existing behaviour).
pub fn parse_message(topic: &str, payload: &str) -> Option<MessageType> {
    match topic {
        ANNOUNCEMENTS_TOPIC => Some(MessageType::Announcement(serde_json::from_str(payload).unwrap())),
        CAPABILITIES_TOPIC => Some(MessageType::Capabilities(serde_json::from_str(payload).unwrap())),
        REQUEST_TOPIC => Some(MessageType::WorkerRequest(serde_json::from_str(payload).unwrap())),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capabilities_round_trips_through_parse_message() {
        let msg = CapabilitiesMessage::new("w1".into(), 1024, 4, "aarch64".into(), Some(vec!["gpu0".into()]));
        let json = serde_json::to_string(&msg).unwrap();
        match parse_message(CAPABILITIES_TOPIC, &json) {
            Some(MessageType::Capabilities(m)) => {
                assert_eq!(m.message_config.worker_id, "w1");
                assert_eq!(m.num_cores, 4);
            }
            other => panic!("unexpected: {other:?}"),
        }
    }

    #[test]
    fn announcement_wire_format_is_unchanged() {
        // Same keys the old struct emitted; the runtime-only mqtt_client field was never serialized.
        let msg = WorkerAnnouncement::new("w1".into(), WorkerAnnouncementType::Online, Some(10));
        let v: serde_json::Value = serde_json::to_value(&msg).unwrap();
        let mut keys: Vec<_> = v.as_object().unwrap().keys().cloned().collect();
        keys.sort();
        assert_eq!(keys, ["announcement_type", "broadcast_interval", "message_config"]);
        assert_eq!(v["message_config"]["topic"], ANNOUNCEMENTS_TOPIC);
    }

    #[test]
    fn start_job_topic_is_per_worker() {
        let msg = WorkerStartJobMessage::new("cli".into(), "sample1".into(), Uuid::nil(), "wf".into());
        assert_eq!(msg.message_config.topic, "/workers/sample1/startjob");
    }

    #[test]
    fn every_topic_has_a_leading_slash() {
        for t in [CAPABILITIES_TOPIC, ANNOUNCEMENTS_TOPIC, REQUEST_TOPIC, START_JOB_CHANNEL] {
            assert!(t.starts_with("/workers/"), "{t}");
        }
    }

    #[test]
    fn request_topic_dispatches() {
        let msg = WorkerRequestMessage::new("w1".into(), Uuid::nil(), "q".into());
        let json = serde_json::to_string(&msg).unwrap();
        assert!(matches!(parse_message(REQUEST_TOPIC, &json), Some(MessageType::WorkerRequest(_))));
    }

    #[test]
    fn unknown_topic_is_none() {
        assert!(parse_message("nope", "{}").is_none());
    }
}
