use serde::Deserialize;
use serde_json::Value;
use thiserror::Error;

const NOTIFICATION_MESSAGE_TYPE: &str = "notification";

/// Typed IPC messages accepted from the embedded Messenger webview.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum IpcMessage {
    Notification(NotificationIpc),
}

/// Notification payload sent by the injected browser notification bridge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct NotificationIpc {
    title: String,
    body: Option<String>,
}

impl NotificationIpc {
    pub(crate) fn new(title: String, body: Option<String>) -> Result<Self, IpcParseError> {
        let notification_title = title.trim().to_owned();

        if notification_title.is_empty() {
            return Err(IpcParseError::EmptyNotificationTitle);
        }

        Ok(Self {
            title: notification_title,
            body: body.as_deref().and_then(normalize_optional_text),
        })
    }

    pub(crate) fn title(&self) -> &str {
        &self.title
    }

    pub(crate) fn body(&self) -> Option<&str> {
        self.body.as_deref()
    }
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

    if message_type != NOTIFICATION_MESSAGE_TYPE {
        return Err(IpcParseError::UnknownMessageType(message_type.to_owned()));
    }

    let raw_notification: RawNotificationMessage =
        serde_json::from_value(payload_value).map_err(|source| {
            IpcParseError::InvalidNotificationPayload {
                message: source.to_string(),
            }
        })?;

    NotificationIpc::new(raw_notification.title, raw_notification.body)
        .map(IpcMessage::Notification)
}

fn normalize_optional_text(text: &str) -> Option<String> {
    let trimmed_text = text.trim();

    if trimmed_text.is_empty() {
        None
    } else {
        Some(trimmed_text.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::{IpcMessage, IpcParseError, parse_ipc_message};

    #[test]
    fn parses_valid_notification_ipc() {
        let payload = r#"{"type":"notification","title":"Messenger test","body":"Native bridge"}"#;

        let message = parse_ipc_message(payload).expect("valid notification payload");

        let IpcMessage::Notification(notification) = message;
        assert_eq!(notification.title(), "Messenger test");
        assert_eq!(notification.body(), Some("Native bridge"));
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
