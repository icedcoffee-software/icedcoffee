//! Safe path joining and runtime socket location.

use std::path::{Component, Path, PathBuf};

use thiserror::Error;

/// Path confinement failure.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum PathError {
    /// Relative path was absolute or escaped the root.
    #[error("path escapes confinement")]
    EscapesRoot,
}

/// Joins `rel` under `root` and ensures the result stays inside `root`.
pub fn confined_join(root: &Path, rel: &Path) -> Result<PathBuf, PathError> {
    if rel.is_absolute() {
        return Err(PathError::EscapesRoot);
    }
    for component in rel.components() {
        if matches!(component, Component::ParentDir) {
            return Err(PathError::EscapesRoot);
        }
    }
    let mut out = root.to_path_buf();
    for component in rel.components() {
        match component {
            Component::Normal(s) => out.push(s),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(PathError::EscapesRoot);
            }
        }
    }
    if !out.starts_with(root) {
        return Err(PathError::EscapesRoot);
    }
    Ok(out)
}

/// Returns the IPC socket path under the XDG runtime dir or `/run/user/{uid}`.
pub fn runtime_socket(xdg_runtime: Option<&Path>, uid: u32) -> PathBuf {
    let base = match xdg_runtime {
        Some(p) => p.to_path_buf(),
        None => PathBuf::from(format!("/run/user/{uid}")),
    };
    base.join("icedcoffee").join("ipc.sock")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn reject_parent() {
        let root = Path::new("/tmp/root");
        let err = confined_join(root, Path::new("../etc/passwd"));
        assert_eq!(err, Err(PathError::EscapesRoot));
    }

    #[test]
    fn accept_child() {
        let root = Path::new("/tmp/root");
        let ok = confined_join(root, Path::new("sub/file"));
        assert!(ok.is_ok());
        assert_eq!(ok.unwrap(), PathBuf::from("/tmp/root/sub/file"));
    }

    #[test]
    fn runtime_socket_default() {
        let p = runtime_socket(None, 1000);
        assert_eq!(p, PathBuf::from("/run/user/1000/icedcoffee/ipc.sock"));
    }
}
