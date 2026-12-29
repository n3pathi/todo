use crate::application::ports::PortResult;
use std::ffi::OsString;
use std::path::PathBuf;

/// Returns where the database lives, creating the folder for the default location.
///
/// The folder of a `TODO_DB` path is not created, so a mistyped path is an error.
pub(crate) fn database_path() -> PortResult<PathBuf> {
    if let Some(path) = custom_path(std::env::var_os("TODO_DB")) {
        return Ok(path);
    }

    let folder = default_folder(std::env::var_os("XDG_DATA_HOME"), std::env::home_dir())
        .ok_or("cannot find your home folder; set TODO_DB to a database path")?;
    std::fs::create_dir_all(&folder)
        .map_err(|error| format!("cannot create {}: {error}", folder.display()))?;
    Ok(folder.join("todo.db"))
}

fn custom_path(todo_db: Option<OsString>) -> Option<PathBuf> {
    todo_db.filter(|path| !path.is_empty()).map(PathBuf::from)
}

/// The XDG specification says to ignore a relative `XDG_DATA_HOME`.
fn default_folder(xdg_data_home: Option<OsString>, home: Option<PathBuf>) -> Option<PathBuf> {
    xdg_data_home
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| {
            home.filter(|path| path.is_absolute())
                .map(|path| path.join(".local/share"))
        })
        .map(|path| path.join("todo"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn todo_db_is_used_as_given() {
        assert_eq!(
            custom_path(Some("my/list.db".into())),
            Some("my/list.db".into())
        );
    }

    #[test]
    fn unset_or_empty_todo_db_is_ignored() {
        assert_eq!(custom_path(None), None);
        assert_eq!(custom_path(Some("".into())), None);
    }

    #[test]
    fn xdg_data_home_comes_before_home() {
        assert_eq!(
            default_folder(Some("/data".into()), Some("/home/me".into())),
            Some("/data/todo".into())
        );
    }

    #[test]
    fn home_is_used_without_a_valid_xdg_data_home() {
        for xdg_data_home in [None, Some("".into()), Some("relative".into())] {
            assert_eq!(
                default_folder(xdg_data_home, Some("/home/me".into())),
                Some("/home/me/.local/share/todo".into())
            );
        }
    }

    #[test]
    fn there_is_no_default_without_a_usable_home() {
        assert_eq!(default_folder(None, None), None);
        assert_eq!(default_folder(None, Some("".into())), None);
    }
}
