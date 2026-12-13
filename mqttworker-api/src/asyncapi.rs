//! AsyncAPI 3.0 description of the worker API, generated from the wire types.
//!
//! Topics and QoS come from the `MqttMessage` impls, so the spec cannot drift
//! from what the runtime publishes. `asyncapi-rust` has no attribute for
//! linking messages to channels, so channels and operations are built here.
use crate::*;
use asyncapi_rust::{
    AsyncApi, AsyncApiSpec, Channel, ChannelRef, MessageRef, MqttOperationBindings, Operation,
    OperationAction, OperationBindings, Parameter,
};
use asyncapi_rust::indexmap::IndexMap;
use mqtt_common::publish::MqttMessage;

#[derive(AsyncApi)]
#[asyncapi(title = "mqttworker", version = "0.1.0", description = "Messages published and consumed by mqttworker")]
#[asyncapi_server(name = "broker", host = "localhost:1883", protocol = "mqtt", mqtt(binding_version = "0.2.0"))]
#[asyncapi_messages(CapabilitiesMessage, WorkerAnnouncement, WorkerRequestMessage, WorkerRequestQuery, WorkerStartJobMessage)]
struct WorkerApi;

/// Parameter names in `{braces}` within a channel address.
fn params(address: &str) -> Vec<String> {
    address.split('{').skip(1).filter_map(|s| s.split('}').next()).map(str::to_string).collect()
}

fn add<T: MqttMessage>(spec: &mut AsyncApiSpec, message: &str, channel: &str, operation: &str, action: OperationAction) {
    let parameters = params(T::CHANNEL);
    let existing = spec.channels.as_mut().and_then(|c| c.get_mut(channel));
    if let Some(existing) = existing {
        // Another message on a channel we already defined.
        existing.messages.get_or_insert_default().insert(
            message.to_string(),
            MessageRef::Reference { reference: format!("#/components/messages/{message}") },
        );
        spec.operations.get_or_insert_default().insert(operation.to_string(), operation_def::<T>(channel, message, action));
        return;
    }
    let channel_def = Channel {
        address: Some(T::CHANNEL.to_string()),
        messages: Some(IndexMap::from([(
            message.to_string(),
            MessageRef::Reference { reference: format!("#/components/messages/{message}") },
        )])),
        parameters: (!parameters.is_empty()).then(|| {
            parameters
                .into_iter()
                .map(|p| (p, Parameter { description: None, default: None, enum_values: None, examples: None, location: None }))
                .collect()
        }),
    };
    spec.channels.get_or_insert_default().insert(channel.to_string(), channel_def);
    spec.operations.get_or_insert_default().insert(operation.to_string(), operation_def::<T>(channel, message, action));
}

fn operation_def<T: MqttMessage>(channel: &str, message: &str, action: OperationAction) -> Operation {
    Operation {
        action,
        channel: ChannelRef { reference: format!("#/channels/{channel}") },
        messages: Some(vec![MessageRef::Reference { reference: format!("#/channels/{channel}/messages/{message}") }]),
        bindings: Some(OperationBindings {
            mqtt: Some(MqttOperationBindings {
                qos: Some(T::QOS as u8),
                retain: Some(false),
                message_expiry_interval: None,
                binding_version: Some("0.2.0".to_string()),
            }),
        }),
    }
}

/// The spec, from the worker's point of view.
pub fn spec() -> AsyncApiSpec {
    let mut spec = WorkerApi::asyncapi_spec();
    add::<CapabilitiesMessage>(&mut spec, "CapabilitiesMessage", "capabilities", "publishCapabilities", OperationAction::Send);
    add::<WorkerAnnouncement>(&mut spec, "WorkerAnnouncement", "announcements", "publishAnnouncement", OperationAction::Send);
    add::<WorkerRequestMessage>(&mut spec, "WorkerRequestMessage", "request", "receiveRequest", OperationAction::Receive);
    add::<WorkerRequestQuery>(&mut spec, "WorkerRequestQuery", "request", "receiveRequestQuery", OperationAction::Receive);
    add::<WorkerStartJobMessage>(&mut spec, "WorkerStartJobMessage", "startJob", "receiveStartJob", OperationAction::Receive);
    spec
}

pub fn spec_json() -> String {
    serde_json::to_string_pretty(&spec()).unwrap() + "\n"
}

#[cfg(test)]
mod tests {
    /// Fails when the committed spec is stale. Regenerate with:
    /// `cargo run -p mqttworker-api --features asyncapi --bin gen-asyncapi > mqttworker-api/asyncapi.json`
    #[test]
    fn committed_spec_is_current() {
        let committed: serde_json::Value = serde_json::from_str(include_str!("../asyncapi.json")).unwrap();
        let generated: serde_json::Value = serde_json::from_str(&super::spec_json()).unwrap();
        assert_eq!(committed, generated, "asyncapi.json is out of date; regenerate it");
    }
}
