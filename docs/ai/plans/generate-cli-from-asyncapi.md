# Generate a CLI from the AsyncAPI spec

**Status: abandoned (not implemented). Kept for reference.**

## Context
`mqttworker-api/asyncapi.json` now describes every worker channel, operation and payload. `workercli` is hand-written. It has one `job run` command, which builds a `WorkerStartJobMessage` and publishes it. Every new message would need a new hand-written command. The goal is a CLI whose commands and flags come from the spec, so a message added to the API appears in the CLI after a spec regeneration.

## Prior art
A search turned up no ready-made MQTT pub/sub CLI generator for AsyncAPI. The official `@asyncapi/generator` templates produce clients, not CLIs, and are Node/Python based. Building our own is small, because the spec already carries everything needed:
- Operations: `action` (send or receive), a channel `$ref`, and the message.
- Channel `address` with `{param}` placeholders, plus `parameters`.
- Payload JSON Schema, with property names, types and `required`.
- MQTT QoS in the operation bindings.

## Recommended approach: runtime-driven CLI (no code generation step)
Embed the spec with `include_str!("../../mqttworker-api/asyncapi.json")`, or re-export it as `mqttworker_api::SPEC_JSON`. Build the clap command tree at startup from that JSON. This avoids a `build.rs` and a second generated artifact that can drift. The existing CI drift check already keeps `asyncapi.json` current.

**Direction mapping.** The spec is written from the worker's point of view. The CLI is the other end:
- Operations with `action: receive` (the worker receives them) become `workercli api publish <operation>`.
  - Example: `receiveStartJob`, `receiveRequest`, `receiveRequestQuery`.
- Operations with `action: send` (the worker sends them) become `workercli api watch <operation>`.
  - It subscribes to the channel and pretty-prints each payload.
  - Example: `publishCapabilities`, `publishAnnouncement`.
  - Optionally a bare `watch` subscribes to everything.

**Flags from the schema.**
- Each payload property becomes `--property-name`. `required` maps to required flags.
- The types `string`, `integer`, `number`, `boolean` and arrays map to clap args. Nested objects and enums get a `--name-json` flag or a `value_parser` of the enum values.
- Channel parameters, such as `{workerId}` in `/workers/{workerId}/startjob`, become required flags. They are substituted into the address.
- Any flag value can be `@path` to read from a file. This covers `--workflow @job.yaml`.
- The `message_config` envelope property is skipped. It is filled in automatically with `direction=Request`, `worker_id` from `CliConfig.client_name`, a new `msg_id`, and the resolved topic.
- The envelope is recognised by the schema `$ref` to `#/components/schemas/Message`.

**Validation before publishing.** Pass the built JSON and the resolved topic to the existing `mqttworker_api::parse_message(topic, payload)`. If it returns `None`, refuse to send. This reuses the real serde types and needs no JSON Schema validator, so no new dependency.
- Limitation: `parse_message` currently decodes only `WorkerRequestMessage` for `/workers/request`. `receiveRequestQuery` shares that channel and would fail validation. Fix this as part of the work, either by trying both shapes in `parse_message` or by splitting the topics. This is the open item noted earlier.

**Publishing.** Use QoS from the spec through the existing `mqtt_common::broker::connect_client_sync` and paho. Reuse `CliConfig::from_file` for the broker and the client name.

**Keep `job run`.** It stays as the friendly hand-written command, but is reimplemented on top of the same publish path (or left alone in the first pass). The generated commands live under `api` so they don't clash.

## Dependencies
No new crates are needed. serde_json, clap, paho and uuid are already in the workspace. The security-check rule for new libraries therefore does not trigger. clap's dynamic builder API (`Command`, `Arg`) is part of the existing `clap` crate. Runtime-built names need `Box::leak` or clap's `Str` support.

## Files to change
- `mqttworker-api/src/lib.rs`: add `pub const SPEC_JSON: &str = include_str!("../asyncapi.json");`. Update `parse_message` so `/workers/request` also accepts `WorkerRequestQuery`.
- `workercli/src/api_cli.rs` (new): parse the spec, build the clap tree, convert matches into a payload `serde_json::Value`, and resolve the topic.
- `workercli/src/main.rs`: add an `api` subcommand dispatched to `api_cli`. The existing static `Cli` struct is kept. A dynamic subtree is mounted with `Command::subcommand` or by handling `api` before the derive parser.
- `workercli/README.md`: document the commands.
- Tests in `workercli` for flag generation from the committed spec.

## Alternatives considered (not recommended)
- **`build.rs` codegen of clap structs:** typed, but a second generated artifact and a larger build step, for the same result.
- **Derive clap on the Rust API types:** duplicates what the spec already says and does not demonstrate generation from the AsyncAPI definition.
- **Node generator templates:** adds a toolchain and gives a client, not a CLI.

## Verification
- `cargo build -p workercli` and `cargo test -p workercli -p mqttworker-api --features asyncapi`.
- Unit tests: for each operation in the committed spec, the generated command exposes the expected flags, the required flags and the resolved topic. The built payload passes `parse_message`.
- `workercli api --help` lists every operation. `workercli api publish --help` shows the flags for each.
- End to end against the broker on `192.168.68.21:1883`. Run `workercli api watch publishAnnouncement` in one terminal and a worker in another. Run `workercli api publish receiveStartJob --worker-id <id> --workflow @job.yaml` and confirm the worker receives it. Note that `workercli` configs use `localhost` today, so a config pointing at `192.168.68.21` is needed.
- Check that adding a message to `mqttworker-api` and regenerating the spec makes a new `api publish` command appear with no `workercli` code change.
