use std::path::{Component, PathBuf};

use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum PathError {
    #[error("Path contains a null byte.")]
    NullByte,
    #[error("Path could not be normalized.")]
    NormalizeFailed,
}

pub fn normalize_user_path(input: &str) -> Result<String, PathError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Ok(String::new());
    }

    if trimmed.contains('\0') {
        return Err(PathError::NullByte);
    }

    let path = PathBuf::from(trimmed);
    if path.exists() {
        return path
            .canonicalize()
            .map(|path| path.to_string_lossy().to_string())
            .map_err(|_| PathError::NormalizeFailed);
    }

    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                normalized.pop();
            }
            Component::Prefix(prefix) => normalized.push(prefix.as_os_str()),
            Component::RootDir => normalized.push(component.as_os_str()),
            Component::Normal(part) => normalized.push(part),
        }
    }

    Ok(normalized.to_string_lossy().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_empty_path() {
        assert_eq!(normalize_user_path("   ").unwrap(), "");
    }

    #[test]
    fn rejects_null_bytes() {
        assert_eq!(
            normalize_user_path("C:\\tmp\0bad"),
            Err(PathError::NullByte)
        );
    }

    #[test]
    fn removes_parent_segments_without_requiring_existence() {
        let normalized = normalize_user_path("C:\\ComfyUI\\input\\..\\output").unwrap();

        assert!(normalized.ends_with("ComfyUI\\output") || normalized.ends_with("ComfyUI/output"));
    }
}
