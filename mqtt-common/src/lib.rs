//! Pieces shared by every module that talks MQTT: the message envelope,
//! broker configuration and connection helpers. Module-specific messages
//! live in each module's own `<module>-api` crate.
pub mod broker;
pub mod envelope;
pub mod publish;
