# mqttworker-api

The contract for the `mqttworker` module: every message a worker publishes or
consumes, as plain serde types, plus a generated
[AsyncAPI 3.0](https://www.asyncapi.com/) description of them. Depends only on
[`mqtt-common`](../mqtt-common) (no `sysinfo`, no live MQTT client state).

Used by `mqttworker`, `mqttboss`, `webwatcher` and `workercli`.

## Messages and topics

All topics have a leading `/` (`/workers/x` and `workers/x` are different MQTT
topics, and the filter `workers/#` does not match `/workers/x`).

| Type | Channel | Direction (worker) | QoS |
|---|---|---|---|
| `CapabilitiesMessage` | `/workers/capabilities` | publishes | 1 |
| `WorkerAnnouncement` (`WorkerAnnouncementType`) | `/workers/announcements` | publishes | 1 |
| `WorkerRequestMessage`, `WorkerRequestQuery` (`RunJob` / `JobStatus` / `Shutdown`) | `/workers/request` | receives | 1 |
| `WorkerStartJobMessage` | `/workers/{workerId}/startjob` | receives | 1 |

`parse_message(topic, payload) -> Option<MessageType>` decodes a raw MQTT
message by topic. Note that `/workers/request` carries two payload shapes
(`WorkerRequestMessage` and `WorkerRequestQuery`) and `parse_message` currently
decodes it as `WorkerRequestMessage` only.

## AsyncAPI spec

`asyncapi.json` is generated from the types in this crate by
`src/asyncapi.rs`, behind the `asyncapi` cargo feature so that
[`asyncapi-rust`](https://crates.io/crates/asyncapi-rust) (pinned to `=0.5.0`)
is not part of any runtime build. Channels and operations come from each
type's `MqttMessage::CHANNEL` / `QOS`, so they cannot drift from the code.

Regenerate after changing a message type or topic:

```bash
cargo run -p mqttworker-api --features asyncapi --bin gen-asyncapi > mqttworker-api/asyncapi.json
```

CI (`.gitea/workflows/asyncapi.yml`) regenerates the spec, fails if the
committed file is stale, runs `cargo test -p mqttworker-api --features asyncapi`
and validates the result with the AsyncAPI CLI. Plain `cargo test` does not run
the staleness test; it needs `--features asyncapi`.

Notes on the generated MQTT bindings: `bindingVersion` must be `"0.2.0"` (the
`asyncapi-rust` examples use `"1.0"`, which fails validation), and
`asyncapi-rust` has no attribute for linking messages to channels, so that is
done in `src/asyncapi.rs`.

## Browsing the spec (AsyncAPI Studio)

`docker-compose.yml` has two dev-only services: `asyncapi-spec` (nginx serving
the spec) and `asyncapi-studio` ([AsyncAPI Studio](https://studio.asyncapi.com/),
rendered docs plus a validating editor).

```bash
docker compose up -d --build asyncapi-studio
# then open http://localhost:8081/?url=http://localhost:8082/asyncapi.json
```

Use your Docker host instead of `localhost` if your Docker context is remote.
The spec is baked into the `asyncapi-spec` image, so re-run with `--build` after
regenerating `asyncapi.json`. Studio only documents the API; it does not talk to
the broker.

## Adding a message

1. Define the struct with `Serialize, Deserialize, Debug, JsonSchema`, plus the
   `cfg_attr` `ToAsyncApiMessage` derive used by the existing types.
2. Implement `MessageConfig` and `MqttMessage` (set `CHANNEL`).
3. Add it to `asyncapi_messages(...)` and to `spec()` in `src/asyncapi.rs`.
4. Regenerate `asyncapi.json`.
