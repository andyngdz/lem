use super::parser::IpcParseError;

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

fn normalize_optional_text(text: &str) -> Option<String> {
    let trimmed_text = text.trim();

    if trimmed_text.is_empty() {
        None
    } else {
        Some(trimmed_text.to_owned())
    }
}
