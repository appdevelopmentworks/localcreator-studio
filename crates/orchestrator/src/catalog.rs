use std::path::Path;

use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::projects::ProjectSummary;

const MIGRATION_001: &str = r#"
CREATE TABLE IF NOT EXISTS schema_migrations (
  version INTEGER PRIMARY KEY,
  applied_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

CREATE TABLE IF NOT EXISTS projects (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  directory_path TEXT NOT NULL UNIQUE,
  project_file_path TEXT NOT NULL,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  archived_at TEXT
);

CREATE TABLE IF NOT EXISTS generation_jobs (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  job_type TEXT NOT NULL,
  plugin_id TEXT NOT NULL,
  plugin_version TEXT NOT NULL,
  capability TEXT NOT NULL,
  original_prompt TEXT NOT NULL,
  accepted_prompt TEXT NOT NULL,
  seed INTEGER,
  settings_json TEXT NOT NULL,
  status TEXT NOT NULL,
  progress INTEGER NOT NULL DEFAULT 0,
  attempt INTEGER NOT NULL DEFAULT 1,
  correlation_id TEXT NOT NULL,
  comfy_prompt_id TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  queued_at TEXT,
  started_at TEXT,
  completed_at TEXT,
  cancelled_at TEXT,
  failed_at TEXT,
  error_json TEXT
);

CREATE INDEX IF NOT EXISTS idx_generation_jobs_project_id ON generation_jobs(project_id);
CREATE INDEX IF NOT EXISTS idx_generation_jobs_status ON generation_jobs(status);
CREATE INDEX IF NOT EXISTS idx_generation_jobs_created_at ON generation_jobs(created_at);

CREATE TABLE IF NOT EXISTS generation_attempts (
  id TEXT PRIMARY KEY,
  job_id TEXT NOT NULL REFERENCES generation_jobs(id) ON DELETE CASCADE,
  attempt_number INTEGER NOT NULL,
  engine_profile TEXT NOT NULL,
  workflow_version TEXT,
  workflow_hash TEXT,
  comfy_prompt_id TEXT,
  status TEXT NOT NULL,
  started_at TEXT,
  completed_at TEXT,
  error_json TEXT
);

CREATE TABLE IF NOT EXISTS output_artifacts (
  id TEXT PRIMARY KEY,
  job_id TEXT NOT NULL REFERENCES generation_jobs(id) ON DELETE CASCADE,
  project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  kind TEXT NOT NULL,
  relative_path TEXT NOT NULL,
  sha256 TEXT,
  created_at TEXT NOT NULL
);

INSERT OR IGNORE INTO schema_migrations(version) VALUES (1);
"#;

#[derive(Debug, Error)]
pub enum CatalogError {
    #[error("Catalog database operation failed.")]
    Sql(#[from] rusqlite::Error),
    #[error("Catalog JSON value could not be serialized or parsed.")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CatalogProject {
    pub id: String,
    pub name: String,
    pub directory_path: String,
    pub project_file_path: String,
    pub created_at: String,
    pub updated_at: String,
    pub archived_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CatalogJob {
    pub id: String,
    pub project_id: String,
    pub job_type: String,
    pub plugin_id: String,
    pub plugin_version: String,
    pub capability: String,
    pub original_prompt: String,
    pub accepted_prompt: String,
    pub seed: Option<i64>,
    pub settings: serde_json::Value,
    pub status: String,
    pub progress: i64,
    pub attempt: i64,
    pub correlation_id: String,
    pub comfy_prompt_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub queued_at: Option<String>,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
    pub cancelled_at: Option<String>,
    pub failed_at: Option<String>,
    pub error: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CreateCatalogJob {
    pub project_id: String,
    pub job_type: String,
    pub plugin_id: String,
    pub plugin_version: String,
    pub capability: String,
    pub original_prompt: String,
    pub accepted_prompt: String,
    pub seed: Option<i64>,
    pub settings: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UpdateCatalogJobStatus {
    pub job_id: String,
    pub status: String,
    pub progress: i64,
    pub comfy_prompt_id: Option<String>,
    pub error: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct OutputArtifactRecord {
    pub id: String,
    pub job_id: String,
    pub project_id: String,
    pub kind: String,
    pub relative_path: String,
    pub sha256: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RegisterOutputArtifact {
    pub job_id: String,
    pub project_id: String,
    pub kind: String,
    pub relative_path: String,
    pub sha256: Option<String>,
}

pub fn initialize_catalog(path: &Path) -> Result<(), CatalogError> {
    let connection = open_catalog(path)?;
    connection.execute_batch(MIGRATION_001)?;
    Ok(())
}

pub fn upsert_project(
    path: &Path,
    project: &ProjectSummary,
) -> Result<CatalogProject, CatalogError> {
    let connection = open_catalog(path)?;
    let manifest = &project.manifest;
    connection.execute(
        r#"
        INSERT INTO projects (id, name, directory_path, project_file_path, created_at, updated_at, archived_at)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, NULL)
        ON CONFLICT(id) DO UPDATE SET
          name = excluded.name,
          directory_path = excluded.directory_path,
          project_file_path = excluded.project_file_path,
          updated_at = excluded.updated_at
        "#,
        params![
            manifest.id,
            manifest.name,
            project.directory_path,
            project.project_file_path,
            manifest.created_at,
            manifest.updated_at
        ],
    )?;

    get_project(&connection, &manifest.id)
}

pub fn list_catalog_projects(
    path: &Path,
    include_archived: bool,
) -> Result<Vec<CatalogProject>, CatalogError> {
    let connection = open_catalog(path)?;
    let query = if include_archived {
        "SELECT id, name, directory_path, project_file_path, created_at, updated_at, archived_at FROM projects ORDER BY updated_at DESC"
    } else {
        "SELECT id, name, directory_path, project_file_path, created_at, updated_at, archived_at FROM projects WHERE archived_at IS NULL ORDER BY updated_at DESC"
    };
    let mut statement = connection.prepare(query)?;
    let rows = statement.query_map([], map_project)?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(CatalogError::from)
}

pub fn get_catalog_project_by_id(
    path: &Path,
    project_id: &str,
) -> Result<CatalogProject, CatalogError> {
    let connection = open_catalog(path)?;
    get_project(&connection, project_id)
}

pub fn create_catalog_job(
    path: &Path,
    input: CreateCatalogJob,
) -> Result<CatalogJob, CatalogError> {
    let connection = open_catalog(path)?;
    let id = uuid::Uuid::new_v4().to_string();
    let now = now_rfc3339();
    let settings_json = serde_json::to_string(&input.settings)?;
    let correlation_id = uuid::Uuid::new_v4().to_string();

    connection.execute(
        r#"
        INSERT INTO generation_jobs (
          id, project_id, job_type, plugin_id, plugin_version, capability,
          original_prompt, accepted_prompt, seed, settings_json, status,
          progress, attempt, correlation_id, created_at, updated_at, queued_at
        )
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, 'queued', 0, 1, ?11, ?12, ?12, ?12)
        "#,
        params![
            id,
            input.project_id,
            input.job_type,
            input.plugin_id,
            input.plugin_version,
            input.capability,
            input.original_prompt,
            input.accepted_prompt,
            input.seed,
            settings_json,
            correlation_id,
            now
        ],
    )?;

    get_job(&connection, &id)
}

pub fn list_catalog_jobs(
    path: &Path,
    project_id: Option<&str>,
) -> Result<Vec<CatalogJob>, CatalogError> {
    let connection = open_catalog(path)?;
    if let Some(project_id) = project_id {
        let mut statement = connection.prepare(
            "SELECT * FROM generation_jobs WHERE project_id = ?1 ORDER BY created_at DESC",
        )?;
        let rows = statement.query_map(params![project_id], map_job)?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(CatalogError::from)
    } else {
        let mut statement =
            connection.prepare("SELECT * FROM generation_jobs ORDER BY created_at DESC")?;
        let rows = statement.query_map([], map_job)?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(CatalogError::from)
    }
}

pub fn get_catalog_job_by_id(path: &Path, job_id: &str) -> Result<CatalogJob, CatalogError> {
    let connection = open_catalog(path)?;
    get_job(&connection, job_id)
}

pub fn update_catalog_job_status(
    path: &Path,
    input: UpdateCatalogJobStatus,
) -> Result<CatalogJob, CatalogError> {
    let connection = open_catalog(path)?;
    let now = now_rfc3339();
    let error_json = input
        .error
        .map(|error| serde_json::to_string(&error))
        .transpose()?;
    let started_at = if input.status == "running" {
        Some(now.clone())
    } else {
        None
    };
    let completed_at = if input.status == "completed" {
        Some(now.clone())
    } else {
        None
    };
    let cancelled_at = if input.status == "cancelled" {
        Some(now.clone())
    } else {
        None
    };
    let failed_at = if input.status == "failed" {
        Some(now.clone())
    } else {
        None
    };

    connection.execute(
        r#"
        UPDATE generation_jobs SET
          status = ?2,
          progress = ?3,
          comfy_prompt_id = COALESCE(?4, comfy_prompt_id),
          error_json = ?5,
          updated_at = ?6,
          started_at = COALESCE(started_at, ?7),
          completed_at = COALESCE(completed_at, ?8),
          cancelled_at = COALESCE(cancelled_at, ?9),
          failed_at = COALESCE(failed_at, ?10)
        WHERE id = ?1
        "#,
        params![
            input.job_id,
            input.status,
            input.progress,
            input.comfy_prompt_id,
            error_json,
            now,
            started_at,
            completed_at,
            cancelled_at,
            failed_at
        ],
    )?;

    get_job(&connection, &input.job_id)
}

pub fn register_output_artifact(
    path: &Path,
    input: RegisterOutputArtifact,
) -> Result<OutputArtifactRecord, CatalogError> {
    let connection = open_catalog(path)?;
    let id = uuid::Uuid::new_v4().to_string();
    let now = now_rfc3339();
    connection.execute(
        r#"
        INSERT INTO output_artifacts (id, job_id, project_id, kind, relative_path, sha256, created_at)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
        "#,
        params![
            id,
            input.job_id,
            input.project_id,
            input.kind,
            input.relative_path,
            input.sha256,
            now
        ],
    )?;

    Ok(OutputArtifactRecord {
        id,
        job_id: input.job_id,
        project_id: input.project_id,
        kind: input.kind,
        relative_path: input.relative_path,
        sha256: input.sha256,
        created_at: now,
    })
}

pub fn interrupted_jobs(path: &Path) -> Result<Vec<CatalogJob>, CatalogError> {
    let connection = open_catalog(path)?;
    let mut statement = connection.prepare(
        "SELECT * FROM generation_jobs WHERE status IN ('queued','starting_engine','running','finalizing','cancel_requested') ORDER BY updated_at ASC",
    )?;
    let rows = statement.query_map([], map_job)?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(CatalogError::from)
}

fn open_catalog(path: &Path) -> Result<Connection, CatalogError> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| {
            CatalogError::Sql(rusqlite::Error::ToSqlConversionFailure(Box::new(error)))
        })?;
    }

    let connection = Connection::open(path)?;
    connection.pragma_update(None, "foreign_keys", "ON")?;
    connection.pragma_update(None, "journal_mode", "WAL")?;
    connection.execute_batch(MIGRATION_001)?;
    Ok(connection)
}

fn get_project(connection: &Connection, id: &str) -> Result<CatalogProject, CatalogError> {
    connection
        .query_row(
            "SELECT id, name, directory_path, project_file_path, created_at, updated_at, archived_at FROM projects WHERE id = ?1",
            params![id],
            map_project,
        )
        .map_err(CatalogError::from)
}

fn get_job(connection: &Connection, id: &str) -> Result<CatalogJob, CatalogError> {
    connection
        .query_row(
            "SELECT * FROM generation_jobs WHERE id = ?1",
            params![id],
            map_job,
        )
        .map_err(CatalogError::from)
}

fn map_project(row: &rusqlite::Row<'_>) -> rusqlite::Result<CatalogProject> {
    Ok(CatalogProject {
        id: row.get(0)?,
        name: row.get(1)?,
        directory_path: row.get(2)?,
        project_file_path: row.get(3)?,
        created_at: row.get(4)?,
        updated_at: row.get(5)?,
        archived_at: row.get(6)?,
    })
}

fn map_job(row: &rusqlite::Row<'_>) -> rusqlite::Result<CatalogJob> {
    let settings_json: String = row.get("settings_json")?;
    let error_json: Option<String> = row.get("error_json")?;
    Ok(CatalogJob {
        id: row.get("id")?,
        project_id: row.get("project_id")?,
        job_type: row.get("job_type")?,
        plugin_id: row.get("plugin_id")?,
        plugin_version: row.get("plugin_version")?,
        capability: row.get("capability")?,
        original_prompt: row.get("original_prompt")?,
        accepted_prompt: row.get("accepted_prompt")?,
        seed: row.get("seed")?,
        settings: serde_json::from_str(&settings_json).map_err(|error| {
            rusqlite::Error::FromSqlConversionFailure(
                settings_json.len(),
                rusqlite::types::Type::Text,
                Box::new(error),
            )
        })?,
        status: row.get("status")?,
        progress: row.get("progress")?,
        attempt: row.get("attempt")?,
        correlation_id: row.get("correlation_id")?,
        comfy_prompt_id: row.get("comfy_prompt_id")?,
        created_at: row.get("created_at")?,
        updated_at: row.get("updated_at")?,
        queued_at: row.get("queued_at")?,
        started_at: row.get("started_at")?,
        completed_at: row.get("completed_at")?,
        cancelled_at: row.get("cancelled_at")?,
        failed_at: row.get("failed_at")?,
        error: error_json
            .as_deref()
            .map(serde_json::from_str)
            .transpose()
            .map_err(|error| {
                rusqlite::Error::FromSqlConversionFailure(
                    error_json.as_ref().map_or(0, String::len),
                    rusqlite::types::Type::Text,
                    Box::new(error),
                )
            })?,
    })
}

fn now_rfc3339() -> String {
    time::OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Rfc3339)
        .expect("Rfc3339 formatting is infallible for current UTC time")
}

#[cfg(test)]
mod tests {
    use tempfile::tempdir;

    use crate::projects::{create_project_in_root, CreateProjectRequest};

    use super::*;

    #[tokio::test]
    async fn initializes_catalog_and_records_project_job_and_output() {
        let dir = tempdir().unwrap();
        let database_path = dir.path().join("catalog.sqlite3");
        initialize_catalog(&database_path).unwrap();

        let project = create_project_in_root(
            &dir.path().join("projects"),
            CreateProjectRequest {
                name: "Catalog Demo".to_owned(),
            },
        )
        .await
        .unwrap();
        let catalog_project = upsert_project(&database_path, &project).unwrap();
        assert_eq!(catalog_project.name, "Catalog Demo");
        assert_eq!(
            get_catalog_project_by_id(&database_path, &project.manifest.id)
                .unwrap()
                .directory_path,
            project.directory_path
        );

        let job = create_catalog_job(
            &database_path,
            CreateCatalogJob {
                project_id: project.manifest.id.clone(),
                job_type: "image".to_owned(),
                plugin_id: "z-image".to_owned(),
                plugin_version: "0.1.0".to_owned(),
                capability: "text-to-image".to_owned(),
                original_prompt: "hello".to_owned(),
                accepted_prompt: "hello".to_owned(),
                seed: Some(42),
                settings: serde_json::json!({"steps": 4}),
            },
        )
        .unwrap();
        assert_eq!(job.status, "queued");

        let running = update_catalog_job_status(
            &database_path,
            UpdateCatalogJobStatus {
                job_id: job.id.clone(),
                status: "running".to_owned(),
                progress: 30,
                comfy_prompt_id: Some("prompt-1".to_owned()),
                error: None,
            },
        )
        .unwrap();
        assert_eq!(running.comfy_prompt_id.as_deref(), Some("prompt-1"));

        let output = register_output_artifact(
            &database_path,
            RegisterOutputArtifact {
                job_id: job.id.clone(),
                project_id: project.manifest.id.clone(),
                kind: "image".to_owned(),
                relative_path: "outputs/images/result.png".to_owned(),
                sha256: Some("abc".to_owned()),
            },
        )
        .unwrap();
        assert_eq!(output.relative_path, "outputs/images/result.png");

        let interrupted = interrupted_jobs(&database_path).unwrap();
        assert_eq!(interrupted.len(), 1);

        let completed = update_catalog_job_status(
            &database_path,
            UpdateCatalogJobStatus {
                job_id: job.id,
                status: "completed".to_owned(),
                progress: 100,
                comfy_prompt_id: None,
                error: None,
            },
        )
        .unwrap();
        assert_eq!(completed.status, "completed");
        assert!(interrupted_jobs(&database_path).unwrap().is_empty());
    }
}
