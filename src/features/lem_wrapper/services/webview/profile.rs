use std::fs;
use std::path::{Path, PathBuf};

use directories::ProjectDirs;
use wry::WebContext;

use super::super::constants::{APP_APPLICATION, APP_ORGANIZATION, APP_QUALIFIER};
use super::WebviewError;

const PROFILE_DIRECTORY_NAME: &str = "webview-profile";

/// Creates a persistent webview context backed by the app data directory.
pub(super) fn create_web_context() -> Result<WebContext, WebviewError> {
    let profile_directory = lem_profile_directory()?;
    fs::create_dir_all(&profile_directory).map_err(|source| WebviewError::ProfileDirectory {
        path: profile_directory.clone(),
        source,
    })?;

    Ok(WebContext::new(Some(profile_directory)))
}

/// Returns the local app data directory used by Lem services.
pub(super) fn lem_app_data_directory() -> Result<PathBuf, WebviewError> {
    let Some(project_dirs) = ProjectDirs::from(APP_QUALIFIER, APP_ORGANIZATION, APP_APPLICATION)
    else {
        return Err(WebviewError::AppDataDirectoryUnavailable);
    };

    Ok(project_dirs.data_local_dir().to_path_buf())
}

fn lem_profile_directory() -> Result<PathBuf, WebviewError> {
    Ok(profile_directory(&lem_app_data_directory()?))
}

fn profile_directory(app_data_directory: &Path) -> PathBuf {
    app_data_directory.join(PROFILE_DIRECTORY_NAME)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{PROFILE_DIRECTORY_NAME, profile_directory};

    #[test]
    fn profile_directory_uses_stable_webview_profile_child() {
        let profile_directory = profile_directory(Path::new("/tmp/lem-data"));

        assert_eq!(
            profile_directory,
            Path::new("/tmp/lem-data").join(PROFILE_DIRECTORY_NAME)
        );
    }
}
