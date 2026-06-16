use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use directories::ProjectDirs;
use notify_rust::Notification;
use thiserror::Error;

const APP_NAME: &str = "Lem";
const MARKER_FILE_NAME: &str = "background-notice-shown";
const NOTICE_SUMMARY: &str = "Lem is still running in the background";
const NOTICE_BODY: &str = "Open it again from the tray icon.";

/// Errors returned when the first-time background notice cannot be shown or recorded.
#[derive(Debug, Error)]
pub(crate) enum BackgroundNoticeError {
    #[error("app data directory is unavailable on this platform")]
    AppDataDirectoryUnavailable,

    #[error("failed to record background notice marker `{path}`")]
    Marker {
        path: PathBuf,
        #[source]
        source: io::Error,
    },

    #[error("failed to display the background notice")]
    Display(#[from] notify_rust::error::Error),
}

/// Shows the "running in the background" notification only the first time the
/// window is hidden, then records a marker so later hides stay silent.
pub(crate) fn notify_running_in_background_once() -> Result<(), BackgroundNoticeError> {
    let Some(project_dirs) = ProjectDirs::from("com", "AndyDNguyen", "Lem") else {
        return Err(BackgroundNoticeError::AppDataDirectoryUnavailable);
    };

    let data_directory = project_dirs.data_local_dir();
    let marker = marker_in(data_directory);

    if marker.exists() {
        return Ok(());
    }

    // Record the marker before showing the notice: if the notification fails
    // the user misses it once, but a failed marker write must never let the
    // notice repeat on every later hide.
    fs::create_dir_all(data_directory).map_err(|source| BackgroundNoticeError::Marker {
        path: marker.clone(),
        source,
    })?;
    fs::write(&marker, b"1").map_err(|source| BackgroundNoticeError::Marker {
        path: marker,
        source,
    })?;

    Notification::new()
        .appname(APP_NAME)
        .summary(NOTICE_SUMMARY)
        .body(NOTICE_BODY)
        .show()?;

    Ok(())
}

fn marker_in(data_directory: &Path) -> PathBuf {
    data_directory.join(MARKER_FILE_NAME)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::marker_in;

    #[test]
    fn marker_in_joins_marker_file_name() {
        let marker = marker_in(Path::new("/tmp/lem-data"));

        assert_eq!(marker, Path::new("/tmp/lem-data/background-notice-shown"));
    }
}
