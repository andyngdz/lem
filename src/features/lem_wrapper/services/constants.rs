#[cfg(any(not(target_os = "windows"), test))]
pub(super) const APP_ID: &str = "dev.andyng.lem";
pub(super) const APP_QUALIFIER: &str = "dev";
pub(super) const APP_ORGANIZATION: &str = "andyng";
pub(super) const APP_APPLICATION: &str = "lem";

#[cfg(target_os = "windows")]
/// Returns no explicit app ID so unpackaged Windows runs use the backend default.
pub(super) fn native_notification_app_id() -> Option<&'static str> {
    None
}

#[cfg(not(target_os = "windows"))]
/// Returns Lem's stable app ID for native notification grouping.
pub(super) fn native_notification_app_id() -> Option<&'static str> {
    Some(APP_ID)
}

#[cfg(test)]
mod tests {
    use super::{
        APP_APPLICATION, APP_ID, APP_ORGANIZATION, APP_QUALIFIER, native_notification_app_id,
    };

    #[test]
    fn app_id_matches_project_directory_parts() {
        let app_id_from_parts = format!("{APP_QUALIFIER}.{APP_ORGANIZATION}.{APP_APPLICATION}");

        assert_eq!(app_id_from_parts, APP_ID);
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn native_notifications_use_backend_default_app_id_on_windows() {
        assert!(native_notification_app_id().is_none());
    }

    #[cfg(not(target_os = "windows"))]
    #[test]
    fn native_notifications_use_declared_app_id_off_windows() {
        assert_eq!(native_notification_app_id(), Some(APP_ID));
    }
}
