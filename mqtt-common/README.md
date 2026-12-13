# mqtt-common

Small library crate shared by every module that talks MQTT. It deliberately
holds only what is *not* specific to one module; each module's own messages
live in its `<module>-api` crate (currently [`mqttworker-api`](../mqttworker-api)).

See the [workspace README](../README.md) for the overall architecture.

## What's in here

- `envelope` — `Message` (direction, worker id, message type, topic, message
  id), `MessageDirection` and the `MessageConfig` trait. The envelope is
  embedded in every wire message and derives `JsonSchema`.
- `publish` — the `MqttMessage` trait. Implementors declare their `CHANNEL`
  (topic address, may contain `{param}` placeholders) and `QOS`, and get a
  `.message()` that builds the `paho_mqtt::Message` to publish. The AsyncAPI
  generator reads the same constants, so the spec and the runtime agree.
- `broker` — `Broker` / `Credentials` configuration structs, `ConnectedClient`,
  and `connect_client_async(broker)` / `connect_client_sync(&broker)`
  (MQTT v5, optional authentication). Connecting no longer publishes an
  "online" announcement; `mqttworker` does that itself.
