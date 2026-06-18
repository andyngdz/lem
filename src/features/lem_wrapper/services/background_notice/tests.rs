use std::path::Path;

use notify_rust::Timeout;

use super::{
    APP_ID, APP_NAME, MARKER_FILE_NAME, NOTICE_BODY, NOTICE_SUMMARY, build_background_notice,
    marker_in,
};

#[test]
fn background_notice_uses_declared_app_id() {
    assert_eq!(APP_ID, "dev.andyng.lem");
}

#[test]
fn background_notice_sets_visible_fields() {
    let notification = build_background_notice();

    assert_eq!(notification.appname, APP_NAME);
    assert_eq!(notification.summary, NOTICE_SUMMARY);
    assert_eq!(notification.body, NOTICE_BODY);
    assert_eq!(notification.timeout, Timeout::Milliseconds(6000));
}

#[test]
fn marker_uses_stable_data_directory_child() {
    let marker_path = marker_in(Path::new("/tmp/lem-data"));

    assert_eq!(
        marker_path,
        Path::new("/tmp/lem-data").join(MARKER_FILE_NAME)
    );
}
