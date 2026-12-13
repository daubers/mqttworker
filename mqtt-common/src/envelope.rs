use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize, Debug, JsonSchema)]
pub enum MessageDirection {
    Request,
    Response,
    Broadcast,
}

#[derive(Serialize, Deserialize, Debug, JsonSchema)]
pub struct Message {
    pub direction: MessageDirection,
    pub worker_id: String,
    pub message_type: String,
    pub topic: String,
    pub msg_id: Option<Uuid>,
}

pub trait MessageConfig {
    fn message_config(&self) -> &Message;
}
