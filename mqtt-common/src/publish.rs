use crate::envelope::MessageConfig;
use paho_mqtt as mqtt;
use serde::Serialize;

/// A wire message that can be turned into an MQTT publish packet.
/// The topic comes from the message's own envelope.
pub trait MqttMessage: MessageConfig + Serialize {
    /// Channel address (topic) this message is published on. May contain
    /// `{param}` placeholders for per-instance topics.
    const CHANNEL: &'static str;
    const QOS: i32 = 1;

    fn topic(&self) -> String {
        self.message_config().topic.clone()
    }

    fn message(&self) -> mqtt::Message {
        mqtt::Message::new(self.topic(), serde_json::to_string(self).unwrap(), Self::QOS)
    }
}
