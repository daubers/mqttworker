# Module-owned MQTT messages with generated contract (AsyncAPI)

## Context
All message types live in the shared `messages` crate (`messages/src/messages.rs`, `mqtt.rs`). Every binary (mqttworker, mqttboss, webwatcher, workercli, web) depends on it. The goal is for each module to own its messages, and for the contract/API library to be generated, like OpenAPI but for MQTT.

## Prior art (research done)
- **AsyncAPI 3.0** is the standard for this, with MQTT bindings for servers, operations and messages.
- **asyncapi-rust 0.5.0** is code-first. It uses `#[derive(ToAsyncApiMessage, AsyncApi)]` on serde and schemars types and emits a JSON spec. It is early development and similar in spirit to utoipa.
- **ruststream** and **server-less** have their own AsyncAPI emitters. MQTT support is unconfirmed.
- Spec-to-Rust generators are thin. Crustagen is unverified for MQTT. `typify` can generate types from JSON Schema.

## Dependency security check (done, metadata only; source not audited)
| Crate | Version | Owner | Notes |
|---|---|---|---|
| asyncapi-rust (+ -codegen, -models) | 0.5.0 | single maintainer (mlilback) | Created Nov 2025, 6 releases, repo has 16 stars and 12 open issues. Dual MIT/Apache. Normal deps are limited to indexmap, schemars, serde, serde_json, syn, quote and proc-macro2. `cargo-husky` is dev-only. |
| schemars | 1.2.3 | GREsau | Very widely used (about 770M downloads), MIT. |
| typify (only if spec-first) | 0.11.0 | Oxide Computer (ahl) | 38M downloads, Apache-2.0, active. |
| ruststream, server-less | n/a | single maintainer | Low adoption (12k and 2k downloads). Not recommended. |

- No RustSec advisories exist for any of these crates (checked the advisory-db repo).
- Main risk is **supply chain on asyncapi-rust**. It is young and has one maintainer. Its crates include a **proc macro** that runs arbitrary code at compile time. The download count (165k) is high compared with its 16 stars, so treat it as unreliable popularity data.
- Its transitive footprint is small and mostly already common (serde, syn, schemars). `indexmap` is the only other new dependency.
- Mitigations before adopting:
  1. Read the `asyncapi-rust-codegen` source and check for a `build.rs`. Pin an exact version (`=0.5.0`) and commit `Cargo.lock`.
  2. Run `cargo audit` (installed) after adding it. Optionally install `cargo-deny` or `cargo-vet`.
  3. Use it only in a spec-generation binary or feature, not in the runtime binaries. The `JsonSchema` derive from schemars is the only part the services need.
  4. If we decide we don't trust it, fall back to schemars alone and write a small AsyncAPI document emitter ourselves. schemars covers the hard part, which is the payload schemas.

## Vetting results (asyncapi-rust 0.5.0, 2026-12-13)
Sources downloaded from static.crates.io into a scratch dir and read, not built.
- SHA-256: asyncapi-rust `b78e4b1b...0931e8`, -codegen `4cfe2656...e2c`, -models `0ff7f79a...ec341`.
- No `build.rs`, no shell scripts, no `unsafe`, no network, process, env or filesystem access in any `src/` (the only `std::fs` hit is a doc comment). About 3.5k lines in total.
- The proc-macro crate uses only `syn`, `quote`, `proc-macro2` and `proc_macro`. It exposes two derives, `ToAsyncApiMessage` and `AsyncApi`.
- `cargo-husky` is dev-only and does not reach consumers.
- `cargo audit` on a scratch project with `asyncapi-rust = "=0.5.0"`, schemars and serde: 25 crates scanned against 1641 advisories, no vulnerabilities.
- Verdict: no red flags. Residual risk is the single maintainer and a young crate, so pin `=0.5.0`, keep `Cargo.lock` committed and re-audit on upgrades.

## Spike findings and module split decision (2026-12-13)
Spike on branch `spike/asyncapi` (uncommitted): derives on the real types work, and the generated spec validates with `@asyncapi/cli`.
- MQTT `bindingVersion` must be `"0.2.0"` (the crate's own examples use "1.0", which fails validation).
- `asyncapi-rust` has no attribute to link messages to channels or operations. We fill `channels[*].messages` and `operations[*].messages` by editing the spec struct in the generator. Channel `parameter(...)` works for dynamic topics such as `workers/{workerId}/startjob`.
- Topics exist twice (spec and runtime strings), so each message type should get a `TOPIC` const and a `QOS` const that both sides use.

**Decision: worker-owned API crate.**
- `mqttworker-api` (new lib crate): worker-owned messages (Capabilities, WorkerAnnouncement, WorkerRequest, WorkerStartJob), the topic and QoS consts, the AsyncAPI generator binary and the committed `asyncapi.json`. Depends on `mqtt-common`. Dependents: mqttworker, mqttboss, workercli, webwatcher.
- `mqtt-common` (new lib crate, replaces `messages`): the `Message` envelope, `MessageDirection`, `Broker`/`Credentials`, and the `connect_client_*` helpers from `mqtt.rs`. `web` depends on this only.
- Each future module adds its own `<module>-api` crate in the same shape.
- Runtime-only state (`mqtt_client` fields, `new()` constructors that read `sysinfo`) must move out of the wire types, so the API crate does not need `sysinfo` or `paho-mqtt` for the schema.
- `process_message` (topic-to-type dispatch) moves to `mqttworker-api` as a `MessageType` enum.

## Status (branch `refactor/mqtt-common`)
Done: `mqtt-common` extracted; `mqttworker-api` created with all worker messages and `parse_message`; `messages` crate removed; AsyncAPI generator behind the `asyncapi` feature with committed `asyncapi.json`; `WorkerRequestQuery` in the spec; leading `/` on every worker topic; Gitea workflow `.gitea/workflows/asyncapi.yml`.
Open: `/workers/request` carries two payload shapes but `parse_message` decodes only `WorkerRequestMessage`; `mqttworker/src/sync_testbed.rs` is dead code that no longer compiles; `cargo audit` reports advisories in existing dependencies (diesel, h2, serde_json, url, quick-xml).

## Recommended approach (code-first)
0. ~~Save this plan to `docs/ai/plans`~~ (done).
1. **Spike (first step):** in a scratch branch, take `CapabilitiesMessage` and `WorkerAnnouncement`. Add `schemars::JsonSchema` and the asyncapi-rust derives, with the topic as an MQTT channel. Generate the spec and check that the topic, QoS and payload schema come out right.
2. **Decide the shape:** each module defines its messages in its own crate or module, and a small build or CLI step emits `asyncapi.json` per module. Consumers use one of two routes. They depend on the owner's crate for Rust types, or they run typify against the published spec.
3. **Remove the shared `messages` crate:** keep only the genuinely shared pieces (`Message` envelope, `MessageDirection`) in a thin `contract` crate. Move `mqtt.rs` connection helpers into a separate transport crate.
4. **Migrate** one message at a time, starting with the worker-owned ones.

## Open questions
- Whether asyncapi-rust handles the `Message` envelope (flattened `message_config`) cleanly.
- Whether consumers want a Rust-crate dependency or a spec-only dependency.

## Verification
- `cargo build --workspace` and `cargo test`.
- The spike output validates against the AsyncAPI 3.0 schema (for example with `asyncapi validate`).
