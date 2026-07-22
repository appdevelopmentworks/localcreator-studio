use std::collections::HashSet;
use std::fs::File;
use std::io::Read;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;
use time::{format_description::well_known::Rfc3339, OffsetDateTime};
use tokio::fs;
use uuid::Uuid;

const PROJECT_SCHEMA_VERSION: u8 = 1;
const PROJECT_FILE_NAME: &str = "project.json";
const EXPORT_SCHEMA_VERSION: u8 = 1;
const EXPORT_MANIFEST_FILE_NAME: &str = "localcreator-export.json";

pub const PROJECT_DIRECTORIES: &[&str] = &[
    "assets/images",
    "assets/audio",
    "assets/video",
    "assets/models3d",
    "outputs/images",
    "outputs/video",
    "outputs/videos",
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
    #[error("Project data is invalid or unsupported.")]
    InvalidProject,
    #[error("Project path is outside the supported portable project layout.")]
    UnsafePath,
    #[error("Project links are not supported.")]
    LinkNotSupported,
    #[error("Project export checksum validation failed.")]
    ChecksumMismatch,
    #[error("The selected source asset type is not supported.")]
    UnsupportedAsset,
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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PortableProjectFile {
    pub relative_path: String,
    pub bytes: u64,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PortableProjectManifest {
    pub schema_version: u8,
    pub original_project_id: String,
    pub project_name: String,
    pub exported_at: String,
    pub files: Vec<PortableProjectFile>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProjectExportResult {
    pub project_id: String,
    pub export_path: String,
    pub file_count: usize,
    pub total_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ImportedProjectAsset {
    pub kind: String,
    pub original_name: String,
    pub relative_path: String,
    pub sha256: String,
    pub bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DiscoveredProjectOutput {
    pub kind: String,
    pub relative_path: String,
    pub sha256: String,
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

pub fn rename_project_manifest(
    project_directory: &Path,
    name: &str,
) -> Result<ProjectSummary, ProjectError> {
    let name = normalize_project_name(name)?;
    let project_file_path = project_directory.join(PROJECT_FILE_NAME);
    let mut manifest = read_project_manifest(&project_file_path)?;
    manifest.name = name;
    manifest.updated_at = now_rfc3339()?;
    write_project_manifest(&project_file_path, &manifest)?;
    Ok(summary(
        manifest,
        project_directory.to_path_buf(),
        project_file_path,
    ))
}

pub fn duplicate_project_in_root(
    source_directory: &Path,
    projects_root: &Path,
    name: &str,
) -> Result<ProjectSummary, ProjectError> {
    let name = normalize_project_name(name)?;
    let source_manifest = read_project_manifest(&source_directory.join(PROJECT_FILE_NAME))?;
    let id = Uuid::new_v4().to_string();
    let final_directory = project_destination(projects_root, &name, &id);
    let staging_directory = projects_root.join(format!(".staging-{id}"));
    ensure_new_destination(&final_directory, &staging_directory)?;

    let result = (|| {
        std::fs::create_dir_all(&staging_directory)?;
        copy_portable_project_files(source_directory, &staging_directory, None)?;
        let now = now_rfc3339()?;
        let manifest = ProjectManifest {
            schema_version: PROJECT_SCHEMA_VERSION,
            id,
            name,
            created_at: now.clone(),
            updated_at: now,
            default_prompt_provider: source_manifest.default_prompt_provider,
            default_prompt_model: source_manifest.default_prompt_model,
            settings: source_manifest.settings,
        };
        write_project_manifest(&staging_directory.join(PROJECT_FILE_NAME), &manifest)?;
        std::fs::rename(&staging_directory, &final_directory)?;
        Ok(summary(
            manifest,
            final_directory.clone(),
            final_directory.join(PROJECT_FILE_NAME),
        ))
    })();

    if result.is_err() {
        let _ = std::fs::remove_dir_all(&staging_directory);
    }
    result
}

pub fn export_project_to_parent(
    source_directory: &Path,
    destination_parent: &Path,
) -> Result<ProjectExportResult, ProjectError> {
    let manifest = read_project_manifest(&source_directory.join(PROJECT_FILE_NAME))?;
    if !destination_parent.is_dir() {
        return Err(ProjectError::UnsafePath);
    }
    let canonical_source = std::fs::canonicalize(source_directory)?;
    let canonical_parent = std::fs::canonicalize(destination_parent)?;
    if canonical_parent.starts_with(&canonical_source) {
        return Err(ProjectError::UnsafePath);
    }
    let directory_name = format!(
        "{}-{}.localcreator-project",
        folder_slug(&manifest.name),
        &manifest.id[..8.min(manifest.id.len())]
    );
    let final_directory = destination_parent.join(directory_name);
    let staging_directory =
        destination_parent.join(format!(".localcreator-export-staging-{}", Uuid::new_v4()));
    ensure_new_destination(&final_directory, &staging_directory)?;

    let result = (|| {
        std::fs::create_dir_all(&staging_directory)?;
        let files = copy_portable_project_files(source_directory, &staging_directory, None)?;
        let exported_at = now_rfc3339()?;
        let export_manifest = PortableProjectManifest {
            schema_version: EXPORT_SCHEMA_VERSION,
            original_project_id: manifest.id.clone(),
            project_name: manifest.name,
            exported_at,
            files,
        };
        let manifest_bytes = serde_json::to_vec_pretty(&export_manifest)?;
        std::fs::write(
            staging_directory.join(EXPORT_MANIFEST_FILE_NAME),
            manifest_bytes,
        )?;
        std::fs::rename(&staging_directory, &final_directory)?;
        Ok(ProjectExportResult {
            project_id: manifest.id,
            export_path: final_directory.to_string_lossy().to_string(),
            file_count: export_manifest.files.len(),
            total_bytes: export_manifest.files.iter().map(|file| file.bytes).sum(),
        })
    })();

    if result.is_err() {
        let _ = std::fs::remove_dir_all(&staging_directory);
    }
    result
}

pub fn import_project_from_bundle(
    source_directory: &Path,
    projects_root: &Path,
) -> Result<ProjectSummary, ProjectError> {
    let export_manifest: PortableProjectManifest = serde_json::from_slice(&std::fs::read(
        source_directory.join(EXPORT_MANIFEST_FILE_NAME),
    )?)?;
    if export_manifest.schema_version != EXPORT_SCHEMA_VERSION || export_manifest.files.is_empty() {
        return Err(ProjectError::InvalidProject);
    }
    validate_export_bundle(source_directory, &export_manifest)?;
    let source_manifest = read_project_manifest(&source_directory.join(PROJECT_FILE_NAME))?;
    let name = normalize_project_name(&source_manifest.name)?;
    let id = Uuid::new_v4().to_string();
    let final_directory = project_destination(projects_root, &name, &id);
    let staging_directory = projects_root.join(format!(".staging-{id}"));
    ensure_new_destination(&final_directory, &staging_directory)?;

    let result = (|| {
        std::fs::create_dir_all(&staging_directory)?;
        copy_portable_project_files(
            source_directory,
            &staging_directory,
            Some(&export_manifest.files),
        )?;
        let now = now_rfc3339()?;
        let manifest = ProjectManifest {
            schema_version: PROJECT_SCHEMA_VERSION,
            id,
            name,
            created_at: now.clone(),
            updated_at: now,
            default_prompt_provider: source_manifest.default_prompt_provider,
            default_prompt_model: source_manifest.default_prompt_model,
            settings: source_manifest.settings,
        };
        write_project_manifest(&staging_directory.join(PROJECT_FILE_NAME), &manifest)?;
        let _ = std::fs::remove_file(staging_directory.join(EXPORT_MANIFEST_FILE_NAME));
        std::fs::rename(&staging_directory, &final_directory)?;
        Ok(summary(
            manifest,
            final_directory.clone(),
            final_directory.join(PROJECT_FILE_NAME),
        ))
    })();

    if result.is_err() {
        let _ = std::fs::remove_dir_all(&staging_directory);
    }
    result
}

pub fn import_assets_into_project(
    project_directory: &Path,
    source_paths: &[PathBuf],
) -> Result<Vec<ImportedProjectAsset>, ProjectError> {
    if source_paths.is_empty() {
        return Ok(Vec::new());
    }

    let mut prepared = Vec::new();
    for source in source_paths {
        let metadata = std::fs::symlink_metadata(source)?;
        if is_link_like(&metadata) {
            return Err(ProjectError::LinkNotSupported);
        }
        if !metadata.is_file() {
            return Err(ProjectError::UnsupportedAsset);
        }
        let original_name = source
            .file_name()
            .and_then(|value| value.to_str())
            .ok_or(ProjectError::UnsupportedAsset)?
            .to_owned();
        let (kind, directory) = asset_kind_and_directory(source)?;
        prepared.push((
            source.clone(),
            original_name,
            kind,
            directory,
            metadata.len(),
        ));
    }

    let mut copied_paths = Vec::new();
    let result = (|| {
        let mut imported = Vec::new();
        for (source, original_name, kind, directory, bytes) in prepared {
            let destination_directory = project_directory.join("assets").join(directory);
            std::fs::create_dir_all(&destination_directory)?;
            let destination = collision_safe_path(&destination_directory, &original_name)?;
            std::fs::copy(&source, &destination)?;
            copied_paths.push(destination.clone());
            let relative_path = relative_slash_path(project_directory, &destination)?;
            imported.push(ImportedProjectAsset {
                kind: kind.to_owned(),
                original_name,
                relative_path,
                sha256: sha256_file(&destination)?,
                bytes,
            });
        }
        Ok(imported)
    })();

    if result.is_err() {
        for path in copied_paths {
            let _ = std::fs::remove_file(path);
        }
    }
    result
}

pub fn discover_project_outputs(
    project_directory: &Path,
) -> Result<Vec<DiscoveredProjectOutput>, ProjectError> {
    let mut outputs = Vec::new();
    for path in collect_regular_files(&project_directory.join("outputs"))? {
        let relative_path = relative_slash_path(project_directory, &path)?;
        let Some(kind) = output_kind(&relative_path) else {
            continue;
        };
        outputs.push(DiscoveredProjectOutput {
            kind: kind.to_owned(),
            relative_path,
            sha256: sha256_file(&path)?,
        });
    }
    outputs.sort_by(|left, right| left.relative_path.cmp(&right.relative_path));
    Ok(outputs)
}

pub fn discover_project_assets(
    project_directory: &Path,
) -> Result<Vec<ImportedProjectAsset>, ProjectError> {
    let mut assets = Vec::new();
    for path in collect_regular_files(&project_directory.join("assets"))? {
        let Ok((kind, _)) = asset_kind_and_directory(&path) else {
            continue;
        };
        let metadata = std::fs::symlink_metadata(&path)?;
        let original_name = path
            .file_name()
            .and_then(|value| value.to_str())
            .ok_or(ProjectError::UnsupportedAsset)?
            .to_owned();
        assets.push(ImportedProjectAsset {
            kind: kind.to_owned(),
            original_name,
            relative_path: relative_slash_path(project_directory, &path)?,
            sha256: sha256_file(&path)?,
            bytes: metadata.len(),
        });
    }
    assets.sort_by(|left, right| left.relative_path.cmp(&right.relative_path));
    Ok(assets)
}

fn read_project_manifest(path: &Path) -> Result<ProjectManifest, ProjectError> {
    let manifest: ProjectManifest = serde_json::from_slice(&std::fs::read(path)?)?;
    if manifest.schema_version != PROJECT_SCHEMA_VERSION
        || manifest.id.trim().is_empty()
        || manifest.name.trim().is_empty()
    {
        return Err(ProjectError::InvalidProject);
    }
    Ok(manifest)
}

fn write_project_manifest(path: &Path, manifest: &ProjectManifest) -> Result<(), ProjectError> {
    std::fs::write(path, serde_json::to_vec_pretty(manifest)?)?;
    Ok(())
}

fn project_destination(root: &Path, name: &str, id: &str) -> PathBuf {
    root.join(format!("{}-{}", folder_slug(name), &id[..8.min(id.len())]))
}

fn ensure_new_destination(final_path: &Path, staging_path: &Path) -> Result<(), ProjectError> {
    std::fs::create_dir_all(final_path.parent().ok_or(ProjectError::UnsafePath)?)?;
    if final_path.exists() || staging_path.exists() {
        return Err(ProjectError::AlreadyExists);
    }
    Ok(())
}

fn copy_portable_project_files(
    source_root: &Path,
    destination_root: &Path,
    selected_files: Option<&[PortableProjectFile]>,
) -> Result<Vec<PortableProjectFile>, ProjectError> {
    let paths = if let Some(selected) = selected_files {
        selected
            .iter()
            .map(|file| {
                let relative = safe_relative_path(&file.relative_path)?;
                Ok(source_root.join(relative))
            })
            .collect::<Result<Vec<_>, ProjectError>>()?
    } else {
        collect_regular_files(source_root)?
    };

    let mut copied = Vec::new();
    for source in paths {
        let relative = source
            .strip_prefix(source_root)
            .map_err(|_| ProjectError::UnsafePath)?;
        if relative == Path::new(EXPORT_MANIFEST_FILE_NAME) {
            continue;
        }
        if !is_portable_project_path(relative) {
            continue;
        }
        let metadata = std::fs::symlink_metadata(&source)?;
        if is_link_like(&metadata) {
            return Err(ProjectError::LinkNotSupported);
        }
        if !metadata.is_file() {
            return Err(ProjectError::UnsafePath);
        }
        let destination = destination_root.join(relative);
        if let Some(parent) = destination.parent() {
            std::fs::create_dir_all(parent)?;
        }
        if destination.exists() {
            return Err(ProjectError::AlreadyExists);
        }
        std::fs::copy(&source, &destination)?;
        copied.push(PortableProjectFile {
            relative_path: relative_slash_path(destination_root, &destination)?,
            bytes: metadata.len(),
            sha256: sha256_file(&destination)?,
        });
    }
    copied.sort_by(|left, right| left.relative_path.cmp(&right.relative_path));
    Ok(copied)
}

fn validate_export_bundle(
    source_root: &Path,
    manifest: &PortableProjectManifest,
) -> Result<(), ProjectError> {
    let mut seen = HashSet::new();
    let mut has_project_file = false;
    for file in &manifest.files {
        if !seen.insert(file.relative_path.clone()) {
            return Err(ProjectError::InvalidProject);
        }
        let relative = safe_relative_path(&file.relative_path)?;
        if !is_portable_project_path(&relative) {
            return Err(ProjectError::UnsafePath);
        }
        if relative == Path::new(PROJECT_FILE_NAME) {
            has_project_file = true;
        }
        let source = source_root.join(relative);
        let metadata = std::fs::symlink_metadata(&source)?;
        if is_link_like(&metadata) {
            return Err(ProjectError::LinkNotSupported);
        }
        if !metadata.is_file()
            || metadata.len() != file.bytes
            || sha256_file(&source)? != file.sha256
        {
            return Err(ProjectError::ChecksumMismatch);
        }
    }
    if !has_project_file {
        return Err(ProjectError::InvalidProject);
    }
    Ok(())
}

fn collect_regular_files(root: &Path) -> Result<Vec<PathBuf>, ProjectError> {
    if !root.exists() {
        return Ok(Vec::new());
    }
    let mut directories = vec![root.to_path_buf()];
    let mut files = Vec::new();
    while let Some(directory) = directories.pop() {
        for entry in std::fs::read_dir(directory)? {
            let entry = entry?;
            let path = entry.path();
            let metadata = std::fs::symlink_metadata(&path)?;
            if is_link_like(&metadata) {
                return Err(ProjectError::LinkNotSupported);
            }
            if metadata.is_dir() {
                directories.push(path);
            } else if metadata.is_file() {
                files.push(path);
            }
        }
    }
    files.sort();
    Ok(files)
}

fn safe_relative_path(value: &str) -> Result<PathBuf, ProjectError> {
    let path = Path::new(value);
    if path.is_absolute()
        || path
            .components()
            .any(|component| !matches!(component, Component::Normal(_)))
    {
        return Err(ProjectError::UnsafePath);
    }
    Ok(path.to_path_buf())
}

fn is_link_like(metadata: &std::fs::Metadata) -> bool {
    if metadata.file_type().is_symlink() {
        return true;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
        return metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0;
    }
    #[cfg(not(windows))]
    false
}

fn is_portable_project_path(path: &Path) -> bool {
    if path == Path::new(PROJECT_FILE_NAME) {
        return true;
    }
    let Some(Component::Normal(first)) = path.components().next() else {
        return false;
    };
    if !matches!(
        first.to_string_lossy().as_ref(),
        "assets" | "outputs" | "thumbnails" | "metadata"
    ) {
        return false;
    }
    !matches!(
        path.extension()
            .and_then(|value| value.to_str())
            .map(str::to_ascii_lowercase)
            .as_deref(),
        Some("log" | "sqlite" | "sqlite3" | "db")
    )
}

fn relative_slash_path(root: &Path, path: &Path) -> Result<String, ProjectError> {
    let relative = path
        .strip_prefix(root)
        .map_err(|_| ProjectError::UnsafePath)?;
    if relative
        .components()
        .any(|component| !matches!(component, Component::Normal(_)))
    {
        return Err(ProjectError::UnsafePath);
    }
    Ok(relative
        .components()
        .map(|component| component.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/"))
}

fn sha256_file(path: &Path) -> Result<String, ProjectError> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0_u8; 1024 * 1024];
    loop {
        let count = file.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        hasher.update(&buffer[..count]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

fn asset_kind_and_directory(path: &Path) -> Result<(&'static str, &'static str), ProjectError> {
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .map(str::to_ascii_lowercase)
        .ok_or(ProjectError::UnsupportedAsset)?;
    match extension.as_str() {
        "png" | "jpg" | "jpeg" | "webp" | "bmp" | "gif" => Ok(("image", "images")),
        "wav" | "mp3" | "flac" | "ogg" | "m4a" | "aac" => Ok(("audio", "audio")),
        "mp4" | "webm" | "mov" | "mkv" | "avi" => Ok(("video", "video")),
        "glb" | "gltf" | "obj" | "fbx" | "stl" => Ok(("3d", "models3d")),
        _ => Err(ProjectError::UnsupportedAsset),
    }
}

fn collision_safe_path(directory: &Path, filename: &str) -> Result<PathBuf, ProjectError> {
    let original = Path::new(filename);
    let stem = original
        .file_stem()
        .and_then(|value| value.to_str())
        .filter(|value| !value.is_empty())
        .unwrap_or("asset");
    let extension = original.extension().and_then(|value| value.to_str());
    for index in 0..10_000_u32 {
        let candidate_name = if index == 0 {
            filename.to_owned()
        } else if let Some(extension) = extension {
            format!("{stem}-{index}.{extension}")
        } else {
            format!("{stem}-{index}")
        };
        let candidate = directory.join(candidate_name);
        if !candidate.exists() {
            return Ok(candidate);
        }
    }
    Err(ProjectError::AlreadyExists)
}

fn output_kind(relative_path: &str) -> Option<&'static str> {
    let path = Path::new(relative_path);
    let extension = path
        .extension()
        .and_then(|value| value.to_str())?
        .to_ascii_lowercase();
    let parent = path.components().nth(1)?.as_os_str().to_string_lossy();
    match (parent.as_ref(), extension.as_str()) {
        ("images", "png" | "jpg" | "jpeg" | "webp") => Some("image"),
        ("video" | "videos", "mp4" | "webm") => Some("video"),
        ("music", "mp3" | "wav" | "flac" | "ogg") => Some("music"),
        ("models3d", "glb") => Some("3d"),
        _ => None,
    }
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

    #[tokio::test]
    async fn renames_display_name_without_moving_or_reidentifying_project() {
        let root = tempdir().unwrap();
        let created = create_project_in_root(
            root.path(),
            CreateProjectRequest {
                name: "Before".to_owned(),
            },
        )
        .await
        .unwrap();
        let directory = PathBuf::from(&created.directory_path);

        let renamed = rename_project_manifest(&directory, "After").unwrap();

        assert_eq!(renamed.manifest.id, created.manifest.id);
        assert_eq!(renamed.manifest.name, "After");
        assert_eq!(renamed.directory_path, created.directory_path);
        assert_eq!(
            read_project_manifest(&directory.join(PROJECT_FILE_NAME))
                .unwrap()
                .name,
            "After"
        );
    }

    #[tokio::test]
    async fn duplicates_project_files_under_a_new_identity() {
        let root = tempdir().unwrap();
        let created = create_project_in_root(
            root.path(),
            CreateProjectRequest {
                name: "Original".to_owned(),
            },
        )
        .await
        .unwrap();
        let source = PathBuf::from(&created.directory_path);
        std::fs::write(source.join("outputs/images/result.png"), b"image").unwrap();
        std::fs::write(source.join("assets/audio/reference.wav"), b"audio").unwrap();

        let duplicated = duplicate_project_in_root(&source, root.path(), "Original copy").unwrap();
        let duplicate_directory = PathBuf::from(&duplicated.directory_path);

        assert_ne!(duplicated.manifest.id, created.manifest.id);
        assert_eq!(duplicated.manifest.name, "Original copy");
        assert_eq!(
            std::fs::read(duplicate_directory.join("outputs/images/result.png")).unwrap(),
            b"image"
        );
        assert_eq!(
            std::fs::read(duplicate_directory.join("assets/audio/reference.wav")).unwrap(),
            b"audio"
        );
        assert!(source.join("outputs/images/result.png").exists());
    }

    #[tokio::test]
    async fn exports_and_imports_checksummed_project_bundle() {
        let project_root = tempdir().unwrap();
        let export_parent = tempdir().unwrap();
        let import_root = tempdir().unwrap();
        let created = create_project_in_root(
            project_root.path(),
            CreateProjectRequest {
                name: "Portable".to_owned(),
            },
        )
        .await
        .unwrap();
        let source = PathBuf::from(&created.directory_path);
        std::fs::write(source.join("outputs/images/result.png"), b"portable image").unwrap();

        let exported = export_project_to_parent(&source, export_parent.path()).unwrap();
        let export_directory = PathBuf::from(&exported.export_path);
        let imported = import_project_from_bundle(&export_directory, import_root.path()).unwrap();

        assert_ne!(imported.manifest.id, created.manifest.id);
        assert_eq!(imported.manifest.name, created.manifest.name);
        assert_eq!(
            std::fs::read(PathBuf::from(imported.directory_path).join("outputs/images/result.png"))
                .unwrap(),
            b"portable image"
        );
    }

    #[tokio::test]
    async fn rejects_tampered_project_bundle() {
        let project_root = tempdir().unwrap();
        let export_parent = tempdir().unwrap();
        let import_root = tempdir().unwrap();
        let created = create_project_in_root(
            project_root.path(),
            CreateProjectRequest {
                name: "Tamper check".to_owned(),
            },
        )
        .await
        .unwrap();
        let source = PathBuf::from(&created.directory_path);
        std::fs::write(source.join("outputs/images/result.png"), b"original").unwrap();
        let exported = export_project_to_parent(&source, export_parent.path()).unwrap();
        let export_directory = PathBuf::from(exported.export_path);
        std::fs::write(
            export_directory.join("outputs/images/result.png"),
            b"tampered",
        )
        .unwrap();

        let result = import_project_from_bundle(&export_directory, import_root.path());

        assert!(matches!(result, Err(ProjectError::ChecksumMismatch)));
    }

    #[tokio::test]
    async fn rejects_traversal_path_in_project_bundle_manifest() {
        let project_root = tempdir().unwrap();
        let export_parent = tempdir().unwrap();
        let import_root = tempdir().unwrap();
        let created = create_project_in_root(
            project_root.path(),
            CreateProjectRequest {
                name: "Traversal check".to_owned(),
            },
        )
        .await
        .unwrap();
        let exported =
            export_project_to_parent(Path::new(&created.directory_path), export_parent.path())
                .unwrap();
        let export_directory = PathBuf::from(exported.export_path);
        let manifest_path = export_directory.join(EXPORT_MANIFEST_FILE_NAME);
        let mut manifest: PortableProjectManifest =
            serde_json::from_slice(&std::fs::read(&manifest_path).unwrap()).unwrap();
        manifest.files[0].relative_path = "../outside.json".to_owned();
        std::fs::write(
            &manifest_path,
            serde_json::to_vec_pretty(&manifest).unwrap(),
        )
        .unwrap();

        let result = import_project_from_bundle(&export_directory, import_root.path());

        assert!(matches!(result, Err(ProjectError::UnsafePath)));
    }

    #[tokio::test]
    async fn imports_source_assets_with_collision_safe_names() {
        let root = tempdir().unwrap();
        let source_a = tempdir().unwrap();
        let source_b = tempdir().unwrap();
        let created = create_project_in_root(
            root.path(),
            CreateProjectRequest {
                name: "Assets".to_owned(),
            },
        )
        .await
        .unwrap();
        let first = source_a.path().join("reference.png");
        let second = source_b.path().join("reference.png");
        std::fs::write(&first, b"first").unwrap();
        std::fs::write(&second, b"second").unwrap();

        let imported =
            import_assets_into_project(Path::new(&created.directory_path), &[first, second])
                .unwrap();
        let discovered = discover_project_assets(Path::new(&created.directory_path)).unwrap();

        assert_eq!(imported.len(), 2);
        assert_eq!(imported[0].relative_path, "assets/images/reference.png");
        assert_eq!(imported[1].relative_path, "assets/images/reference-1.png");
        assert_ne!(imported[0].sha256, imported[1].sha256);
        assert_eq!(discovered.len(), 2);
    }
}
