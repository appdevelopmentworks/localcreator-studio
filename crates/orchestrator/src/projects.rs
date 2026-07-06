use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use thiserror::Error;
use time::{format_description::well_known::Rfc3339, OffsetDateTime};
use tokio::fs;
use uuid::Uuid;

const PROJECT_SCHEMA_VERSION: u8 = 1;
const PROJECT_FILE_NAME: &str = "project.json";

pub const PROJECT_DIRECTORIES: &[&str] = &[
    "assets/images",
    "assets/audio",
    "assets/video",
    "assets/models3d",
    "outputs/images",
    "outputs/video",
    "outputs/music",
    "outputs/models3d",
    "thumbnails",
    "metadata",
];

#[derive(Debug, Error)]
pub enum ProjectError {
    #[error("Project name must not be empty.")]
    EmptyName,
    #[error("Project name contains characters that are not safe for a Windows folder.")]
    UnsafeName,
    #[error("Project directory already exists.")]
    AlreadyExists,
    #[error("Project JSON could not be serialized or parsed.")]
    Json(#[from] serde_json::Error),
    #[error("Project timestamp could not be formatted.")]
    Time(#[from] time::error::Format),
    #[error("Project file or directory could not be read or written.")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CreateProjectRequest {
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProjectManifest {
    pub schema_version: u8,
    pub id: String,
    pub name: String,
    pub created_at: String,
    pub updated_at: String,
    #[serde(default)]
    pub default_prompt_provider: Option<String>,
    #[serde(default)]
    pub default_prompt_model: Option<String>,
    #[serde(default = "empty_settings")]
    pub settings: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProjectSummary {
    pub manifest: ProjectManifest,
    pub directory_path: String,
    pub project_file_path: String,
}

pub async fn create_project_in_root(
    root: &Path,
    request: CreateProjectRequest,
) -> Result<ProjectSummary, ProjectError> {
    let name = normalize_project_name(&request.name)?;
    let id = Uuid::new_v4().to_string();
    let short_id = &id[..8];
    let directory_name = format!("{}-{short_id}", folder_slug(&name));
    let directory_path = root.join(directory_name);

    if directory_path.exists() {
        return Err(ProjectError::AlreadyExists);
    }

    fs::create_dir_all(&directory_path).await?;
    for directory in PROJECT_DIRECTORIES {
        fs::create_dir_all(directory_path.join(directory)).await?;
    }

    let now = now_rfc3339()?;
    let manifest = ProjectManifest {
        schema_version: PROJECT_SCHEMA_VERSION,
        id,
        name,
        created_at: now.clone(),
        updated_at: now,
        default_prompt_provider: None,
        default_prompt_model: None,
        settings: empty_settings(),
    };

    let project_file_path = directory_path.join(PROJECT_FILE_NAME);
    let content = serde_json::to_string_pretty(&manifest)?;
    fs::write(&project_file_path, content).await?;

    Ok(summary(manifest, directory_path, project_file_path))
}

pub async fn list_projects_in_root(root: &Path) -> Result<Vec<ProjectSummary>, ProjectError> {
    if !root.exists() {
        return Ok(Vec::new());
    }

    let mut projects = Vec::new();
    let mut entries = fs::read_dir(root).await?;

    while let Some(entry) = entries.next_entry().await? {
        let metadata = entry.metadata().await?;
        if !metadata.is_dir() {
            continue;
        }

        let directory_path = entry.path();
        let project_file_path = directory_path.join(PROJECT_FILE_NAME);
        let Ok(content) = fs::read_to_string(&project_file_path).await else {
            continue;
        };
        let Ok(manifest) = serde_json::from_str::<ProjectManifest>(&content) else {
            continue;
        };

        if manifest.schema_version != PROJECT_SCHEMA_VERSION || manifest.name.trim().is_empty() {
            continue;
        }

        projects.push(summary(manifest, directory_path, project_file_path));
    }

    projects.sort_by(|left, right| {
        right
            .manifest
            .updated_at
            .cmp(&left.manifest.updated_at)
            .then_with(|| left.manifest.name.cmp(&right.manifest.name))
    });

    Ok(projects)
}

fn normalize_project_name(input: &str) -> Result<String, ProjectError> {
    let name = input.trim();
    if name.is_empty() {
        return Err(ProjectError::EmptyName);
    }

    if name.chars().any(|character| {
        character.is_control()
            || matches!(
                character,
                '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|'
            )
    }) {
        return Err(ProjectError::UnsafeName);
    }

    Ok(name.to_owned())
}

fn folder_slug(name: &str) -> String {
    let slug: String = name
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || matches!(character, '-' | '_') {
                character.to_ascii_lowercase()
            } else if character.is_whitespace() {
                '-'
            } else {
                '_'
            }
        })
        .collect();

    let compact = slug
        .split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-");

    if compact.trim_matches('_').is_empty() {
        "project".to_owned()
    } else {
        compact
    }
}

fn now_rfc3339() -> Result<String, ProjectError> {
    Ok(OffsetDateTime::now_utc().format(&Rfc3339)?)
}

fn summary(
    manifest: ProjectManifest,
    directory_path: PathBuf,
    project_file_path: PathBuf,
) -> ProjectSummary {
    ProjectSummary {
        manifest,
        directory_path: directory_path.to_string_lossy().to_string(),
        project_file_path: project_file_path.to_string_lossy().to_string(),
    }
}

fn empty_settings() -> serde_json::Value {
    serde_json::json!({})
}

#[cfg(test)]
mod tests {
    use tempfile::tempdir;

    use super::*;

    #[tokio::test]
    async fn creates_project_folder_layout_and_manifest() {
        let root = tempdir().unwrap();
        let project = create_project_in_root(
            root.path(),
            CreateProjectRequest {
                name: "Demo Project".to_owned(),
            },
        )
        .await
        .unwrap();

        let directory = PathBuf::from(&project.directory_path);
        assert_eq!(project.manifest.schema_version, 1);
        assert_eq!(project.manifest.name, "Demo Project");
        assert!(directory.join("project.json").exists());
        assert!(directory.join("assets/images").exists());
        assert!(directory.join("outputs/models3d").exists());
        assert!(directory.join("metadata").exists());

        let content = fs::read_to_string(&project.project_file_path)
            .await
            .unwrap();
        assert!(content.contains("\"schema_version\": 1"));
        assert!(!content.contains("API_KEY"));
    }

    #[tokio::test]
    async fn rejects_empty_or_unsafe_names() {
        let root = tempdir().unwrap();

        let empty = create_project_in_root(
            root.path(),
            CreateProjectRequest {
                name: "   ".to_owned(),
            },
        )
        .await;
        assert!(matches!(empty, Err(ProjectError::EmptyName)));

        let unsafe_name = create_project_in_root(
            root.path(),
            CreateProjectRequest {
                name: "bad/name".to_owned(),
            },
        )
        .await;
        assert!(matches!(unsafe_name, Err(ProjectError::UnsafeName)));
    }

    #[tokio::test]
    async fn lists_valid_projects_and_ignores_invalid_folders() {
        let root = tempdir().unwrap();
        let created = create_project_in_root(
            root.path(),
            CreateProjectRequest {
                name: "First".to_owned(),
            },
        )
        .await
        .unwrap();

        let invalid = root.path().join("invalid");
        fs::create_dir_all(&invalid).await.unwrap();
        fs::write(invalid.join("project.json"), "{not json")
            .await
            .unwrap();

        let projects = list_projects_in_root(root.path()).await.unwrap();

        assert_eq!(projects.len(), 1);
        assert_eq!(projects[0].manifest.id, created.manifest.id);
    }
}
