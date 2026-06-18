use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use notify_rust::Notification;
use thiserror::Error;

use super::webview;

const APP_NAME: &str = "Lem";
const NOTICE_SUMMARY: &str = "Lem is still running in the background";
const NOTICE_BODY: &str = "Use the tray icon to reopen or quit Lem.";
const MARKER_FILE_NAME: &str = "background-notice-shown";

/// Errors returned when the first-run background notice cannot be processed.
#[derive(Debug, Error)]
pub(crate) enum BackgroundNoticeError {
    #[error("failed to resolve Lem app data directory")]
    AppDataDirectory(#[from] webview::WebviewError),

    #[error("failed to create background notice marker parent `{path}`")]
    CreateMarkerParent {
        path: PathBuf,
        #[source]
        source: io::Error,
    },

    #[error("failed to record background notice marker `{path}`")]
    RecordMarker {
        path: PathBuf,
        #[source]
        source: io::Error,
    },

    #[error("failed to display background notice")]
    Display(#[from] notify_rust::error::Error),
}

/// Shows the background-running notice only once for the current app data directory.
pub(crate) fn notify_running_in_background_once() -> Result<(), BackgroundNoticeError> {
    let marker_path = marker_in(&webview::app_data_directory()?);

    if marker_path.exists() {
        return Ok(());
    }

    show_background_notice()?;
    record_marker(&marker_path)
}

fn marker_in(data_directory: &Path) -> PathBuf {
    data_directory.join(MARKER_FILE_NAME)
}

fn show_background_notice() -> Result<(), BackgroundNoticeError> {
    Notification::new()
        .appname(APP_NAME)
        .summary(NOTICE_SUMMARY)
        .body(NOTICE_BODY)
        .show()?;

    Ok(())
}

fn record_marker(marker_path: &Path) -> Result<(), BackgroundNoticeError> {
    if let Some(parent_directory) = marker_path.parent() {
        fs::create_dir_all(parent_directory).map_err(|source| {
            BackgroundNoticeError::CreateMarkerParent {
                path: parent_directory.to_path_buf(),
                source,
            }
        })?;
    }

    fs::write(marker_path, b"shown").map_err(|source| BackgroundNoticeError::RecordMarker {
        path: marker_path.to_path_buf(),
        source,
    })
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{MARKER_FILE_NAME, marker_in};

    #[test]
    fn marker_uses_stable_data_directory_child() {
        let marker_path = marker_in(Path::new("/tmp/lem-data"));

        assert_eq!(
            marker_path,
            Path::new("/tmp/lem-data").join(MARKER_FILE_NAME)
        );
    }
}
