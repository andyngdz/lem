use super::super::domain::NotificationIpc;
use super::constants::APP_ID;
use notify_rust::Notification;
use thiserror::Error;

const APP_NAME: &str = "Lem";

/// Errors returned when native notification display fails.
#[derive(Debug, Error)]
pub(crate) enum NativeNotificationError {
    #[error("failed to display native notification")]
    Display(#[from] notify_rust::error::Error),
}

/// Native notification fields derived from a bridged web notification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct NativeNotification {
    app_name: String,
    summary: String,
    body: Option<String>,
}

impl NativeNotification {
    pub(crate) fn from_ipc(notification: &NotificationIpc) -> Self {
        Self {
            app_name: APP_NAME.to_owned(),
            summary: notification.title().to_owned(),
            body: notification.body().map(str::to_owned),
        }
    }

    pub(crate) fn app_name(&self) -> &str {
        &self.app_name
    }

    pub(crate) fn summary(&self) -> &str {
        &self.summary
    }

    pub(crate) fn body(&self) -> Option<&str> {
        self.body.as_deref()
    }
}

/// Displays a bridged web notification through the host operating system.
pub(crate) fn show_native_notification(
    notification: &NotificationIpc,
) -> Result<(), NativeNotificationError> {
    build_notification(&NativeNotification::from_ipc(notification)).show()?;
    Ok(())
}

fn build_notification(notification: &NativeNotification) -> Notification {
    let mut native_notification = Notification::new();
    native_notification
        .app_id(APP_ID)
        .appname(notification.app_name())
        .summary(notification.summary());

    if let Some(body) = notification.body() {
        native_notification.body(body);
    }

    native_notification
}

#[cfg(test)]
mod tests {
    use super::super::super::domain::NotificationIpc;
    use super::{APP_ID, APP_NAME, NativeNotification, build_notification};

    #[test]
    fn native_notification_uses_declared_app_id() {
        assert_eq!(APP_ID, "dev.andyng.lem");
    }

    #[test]
    fn maps_ipc_notification_to_native_fields() {
        let notification =
            NotificationIpc::new("Lem test".to_owned(), Some("Native bridge".to_owned()))
                .expect("valid notification");

        let native_notification = NativeNotification::from_ipc(&notification);

        assert_eq!(native_notification.app_name(), APP_NAME);
        assert_eq!(native_notification.summary(), "Lem test");
        assert_eq!(native_notification.body(), Some("Native bridge"));
    }

    #[test]
    fn native_builder_sets_display_fields_without_showing() {
        let notification =
            NotificationIpc::new("Lem test".to_owned(), Some("Native bridge".to_owned()))
                .expect("valid notification");
        let native_notification = NativeNotification::from_ipc(&notification);

        let display_notification = build_notification(&native_notification);

        assert_eq!(display_notification.appname, APP_NAME);
        assert_eq!(display_notification.summary, "Lem test");
        assert_eq!(display_notification.body, "Native bridge");
    }

    #[test]
    fn native_builder_leaves_missing_body_empty_without_showing() {
        let notification =
            NotificationIpc::new("Lem test".to_owned(), None).expect("valid notification");
        let native_notification = NativeNotification::from_ipc(&notification);

        let display_notification = build_notification(&native_notification);

        assert_eq!(display_notification.body, "");
    }
}
