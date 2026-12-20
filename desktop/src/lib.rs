//! ZLink desktop companion foundation.
//!
//! Networking, pairing, and OS input adapters are intentionally not enabled yet.
//! Do not expose a control listener until authenticated pairing and transport
//! security have been implemented.

use serde::{Deserialize, Serialize};

pub const PROTOCOL_VERSION: u16 = 1;
pub const MAX_SESSION_ID_LEN: usize = 128;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Envelope {
    pub protocol: u16,
    pub session_id: String,
    pub sequence: u64,
    #[serde(rename = "type")]
    pub event_type: EventType,
    pub payload: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum EventType {
    #[serde(rename = "mouse.move")]
    MouseMove,
    #[serde(rename = "mouse.button")]
    MouseButton,
    #[serde(rename = "mouse.scroll")]
    MouseScroll,
    #[serde(rename = "keyboard.down")]
    KeyboardDown,
    #[serde(rename = "keyboard.up")]
    KeyboardUp,
    #[serde(rename = "keyboard.text")]
    KeyboardText,
    #[serde(rename = "media.command")]
    MediaCommand,
    #[serde(rename = "presentation.command")]
    PresentationCommand,
    #[serde(rename = "connection.ping")]
    ConnectionPing,
    #[serde(rename = "connection.pong")]
    ConnectionPong,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ValidationError {
    UnsupportedVersion,
    InvalidSessionId,
    PayloadMustBeObject,
}

impl Envelope {
    /// Validate the protocol envelope before dispatching to any platform adapter.
    /// This does not authenticate a peer or authorize a capability.
    pub fn validate(&self) -> Result<(), ValidationError> {
        if self.protocol != PROTOCOL_VERSION {
            return Err(ValidationError::UnsupportedVersion);
        }
        if self.session_id.len() < 16 || self.session_id.len() > MAX_SESSION_ID_LEN {
            return Err(ValidationError::InvalidSessionId);
        }
        if !self.payload.is_object() {
            return Err(ValidationError::PayloadMustBeObject);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message() -> Envelope {
        Envelope {
            protocol: PROTOCOL_VERSION,
            session_id: "0123456789abcdef".into(),
            sequence: 1,
            event_type: EventType::MouseMove,
            payload: serde_json::json!({"dx": 1.0, "dy": -2.0}),
        }
    }

    #[test]
    fn accepts_valid_envelope() {
        assert_eq!(message().validate(), Ok(()));
    }

    #[test]
    fn rejects_wrong_protocol_version() {
        let mut msg = message();
        msg.protocol = 99;
        assert_eq!(msg.validate(), Err(ValidationError::UnsupportedVersion));
    }

    #[test]
    fn rejects_short_session_id() {
        let mut msg = message();
        msg.session_id = "short".into();
        assert_eq!(msg.validate(), Err(ValidationError::InvalidSessionId));
    }

    #[test]
    fn serializes_event_type_as_protocol_name() {
        let value = serde_json::to_value(message()).unwrap();
        assert_eq!(value["type"], "mouse.move");
    }
}
