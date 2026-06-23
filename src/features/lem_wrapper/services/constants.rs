#[cfg(any(target_os = "windows", test))]
pub(super) const APP_ID: &str = "dev.andyng.lem";
pub(super) const APP_QUALIFIER: &str = "dev";
pub(super) const APP_ORGANIZATION: &str = "andyng";
pub(super) const APP_APPLICATION: &str = "lem";

#[cfg(target_os = "windows")]
/// Applies Lem's installed Windows AppUserModelID to native notifications.
pub(super) fn apply_native_notification_app_id(notification: &mut notify_rust::Notification) {
    notification.app_id(APP_ID);
}

#[cfg(not(target_os = "windows"))]
/// Leaves native notifications unchanged on platforms without `notify-rust` app ID support.
pub(super) fn apply_native_notification_app_id(_notification: &mut notify_rust::Notification) {}

#[cfg(test)]
mod tests {
    use super::{APP_APPLICATION, APP_ID, APP_ORGANIZATION, APP_QUALIFIER};

    #[test]
    fn app_id_matches_project_directory_parts() {
        let app_id_from_parts = format!("{APP_QUALIFIER}.{APP_ORGANIZATION}.{APP_APPLICATION}");

        assert_eq!(app_id_from_parts, APP_ID);
    }
}
