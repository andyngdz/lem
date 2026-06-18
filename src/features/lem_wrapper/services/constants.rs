pub(super) const APP_ID: &str = "dev.andyng.lem";
pub(super) const APP_QUALIFIER: &str = "dev";
pub(super) const APP_ORGANIZATION: &str = "andyng";
pub(super) const APP_APPLICATION: &str = "lem";

#[cfg(test)]
mod tests {
    use super::{APP_APPLICATION, APP_ID, APP_ORGANIZATION, APP_QUALIFIER};

    #[test]
    fn app_id_matches_project_directory_parts() {
        let app_id_from_parts = format!("{APP_QUALIFIER}.{APP_ORGANIZATION}.{APP_APPLICATION}");

        assert_eq!(app_id_from_parts, APP_ID);
    }
}
