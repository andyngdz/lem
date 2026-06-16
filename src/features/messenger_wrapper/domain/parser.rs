use serde::Deserialize;
use serde_json::Value;
use thiserror::Error;

use super::notification::NotificationIpc;

const NOTIFICATION_MESSAGE_TYPE: &str = "notification";

/// Typed IPC messages accepted from the embedded Messenger webview.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum IpcMessage {
    Notification(NotificationIpc),
}

/// Errors returned when an incoming webview IPC payload cannot be accepted.
#[derive(Debug, Error, PartialEq, Eq)]
pub(crate) enum IpcParseError {
    #[error("IPC payload is not valid JSON: {message}")]
    InvalidJson { message: String },

    #[error("IPC message type is missing or invalid")]
    InvalidMessageType,

    #[error("unsupported IPC message type `{0}`")]
    UnknownMessageType(String),

    #[error("notification title cannot be empty")]
    EmptyNotificationTitle,

    #[error("notification payload is invalid: {message}")]
    InvalidNotificationPayload { message: String },
}

#[derive(Debug, Deserialize)]
struct RawNotificationMessage {
    title: String,
    body: Option<String>,
}

/// Parses a raw wry IPC payload into a typed application message.
pub(crate) fn parse_ipc_message(payload: &str) -> Result<IpcMessage, IpcParseError> {
    let payload_value: Value =
        serde_json::from_str(payload).map_err(|source| IpcParseError::InvalidJson {
            message: source.to_string(),
        })?;

    let Some(message_type) = payload_value.get("type").and_then(Value::as_str) else {
        return Err(IpcParseError::InvalidMessageType);
    };

    match message_type {
        NOTIFICATION_MESSAGE_TYPE => parse_notification_message(payload_value),
        other_message_type => Err(IpcParseError::UnknownMessageType(
            other_message_type.to_owned(),
        )),
    }
}

fn parse_notification_message(payload_value: Value) -> Result<IpcMessage, IpcParseError> {
    let raw_notification: RawNotificationMessage =
        serde_json::from_value(payload_value).map_err(|source| {
            IpcParseError::InvalidNotificationPayload {
                message: source.to_string(),
            }
        })?;

    NotificationIpc::new(raw_notification.title, raw_notification.body)
        .map(IpcMessage::Notification)
}

#[cfg(test)]
mod tests {
    use super::{IpcMessage, IpcParseError, parse_ipc_message};

    #[test]
    fn parses_valid_notification_ipc() {
        let payload = r#"{"type":"notification","title":"Messenger test","body":"Native bridge"}"#;

        let message = parse_ipc_message(payload).expect("valid notification payload");

        match message {
            IpcMessage::Notification(notification) => {
                assert_eq!(notification.title(), "Messenger test");
                assert_eq!(notification.body(), Some("Native bridge"));
            }
        }
    }

    #[test]
    fn rejects_invalid_json() {
        let error = parse_ipc_message("{").expect_err("invalid JSON should fail");

        assert!(matches!(error, IpcParseError::InvalidJson { .. }));
    }

    #[test]
    fn rejects_unknown_message_type() {
        let payload = r#"{"type":"unknown","title":"Messenger test"}"#;

        let error = parse_ipc_message(payload).expect_err("unknown type should fail");

        assert_eq!(
            error,
            IpcParseError::UnknownMessageType("unknown".to_owned())
        );
    }

    #[test]
    fn rejects_empty_notification_title() {
        let payload = r#"{"type":"notification","title":"   ","body":"Native bridge"}"#;

        let error = parse_ipc_message(payload).expect_err("empty title should fail");

        assert_eq!(error, IpcParseError::EmptyNotificationTitle);
    }
}
