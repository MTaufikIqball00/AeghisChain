pub mod repos;

use aegis_core::{AppError, AppResult, AuditLogEntry, ContractRecord, Project, User};
use chrono::{DateTime, Utc};
use sqlx::{sqlite::SqlitePoolOptions, Row, SqlitePool};
use std::path::Path;
use uuid::Uuid;

#[derive(Clone)]
pub struct Database {
    pool: SqlitePool,
}

impl Database {
    pub async fn connect(database_url: &str) -> AppResult<Self> {
        if let Some(rest) = database_url.strip_prefix("sqlite://") {
            let file_part = rest.split('?').next().unwrap_or(rest);
            if file_part != ":memory:" && !file_part.is_empty() {
                if let Some(parent) = Path::new(file_part).parent() {
                    if !parent.as_os_str().is_empty() {
                        std::fs::create_dir_all(parent)
                            .map_err(|e| AppError::Database(format!("mkdir failed: {e}")))?;
                    }
                }
            }
        }

        let pool = SqlitePoolOptions::new()
            .max_connections(10)
            .connect(database_url)
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;

        sqlx::migrate!("./migrations")
            .run(&pool)
            .await
            .map_err(|e| AppError::Database(format!("migration failed: {e}")))?;

        Ok(Self { pool })
    }

    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }

    pub async fn health_check(&self) -> AppResult<()> {
        sqlx::query("SELECT 1")
            .execute(&self.pool)
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    // --- Users ---

    pub async fn create_user(
        &self,
        email: &str,
        display_name: &str,
        password_hash: &str,
        role: &str,
    ) -> AppResult<User> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now();
        let now_str = now.to_rfc3339();
        sqlx::query(
            "INSERT INTO users (id, email, display_name, password_hash, role, created_at) VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(email)
        .bind(display_name)
        .bind(password_hash)
        .bind(role)
        .bind(&now_str)
        .execute(&self.pool)
        .await
        .map_err(|e| {
            let msg = e.to_string();
            if msg.contains("UNIQUE") {
                AppError::Conflict("email already registered".to_string())
            } else {
                AppError::Database(msg)
            }
        })?;

        Ok(User {
            id,
            email: email.to_string(),
            display_name: display_name.to_string(),
            role: role.to_string(),
            created_at: now,
        })
    }

    pub async fn find_user_by_email(&self, email: &str) -> AppResult<Option<(User, String)>> {
        let row = sqlx::query(
            "SELECT id, email, display_name, password_hash, role, created_at FROM users WHERE email = ?",
        )
        .bind(email)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::Database(e.to_string()))?;

        Ok(row.map(|r| {
            let created_raw: String = r.get("created_at");
            let created_at = DateTime::parse_from_rfc3339(&created_raw)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now());
            let user = User {
                id: r.get("id"),
                email: r.get("email"),
                display_name: r.get("display_name"),
                role: r.get("role"),
                created_at,
            };
            let hash: String = r.get("password_hash");
            (user, hash)
        }))
    }

    pub async fn find_user_by_id(&self, id: &str) -> AppResult<Option<User>> {
        let row = sqlx::query(
            "SELECT id, email, display_name, role, created_at FROM users WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::Database(e.to_string()))?;

        Ok(row.map(|r| {
            let created_raw: String = r.get("created_at");
            let created_at = DateTime::parse_from_rfc3339(&created_raw)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now());
            User {
                id: r.get("id"),
                email: r.get("email"),
                display_name: r.get("display_name"),
                role: r.get("role"),
                created_at,
            }
        }))
    }

    pub async fn count_users(&self) -> AppResult<i64> {
        let row = sqlx::query("SELECT COUNT(*) as cnt FROM users")
            .fetch_one(&self.pool)
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(row.get("cnt"))
    }

    // --- Projects ---

    pub async fn create_project(
        &self,
        name: &str,
        description: &str,
        network: &str,
        repository_url: Option<&str>,
        owner_id: &str,
    ) -> AppResult<Project> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now();
        let now_str = now.to_rfc3339();
        sqlx::query(
            "INSERT INTO projects (id, name, description, network, repository_url, owner_id, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(name)
        .bind(description)
        .bind(network)
        .bind(repository_url)
        .bind(owner_id)
        .bind(&now_str)
        .bind(&now_str)
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::Database(e.to_string()))?;

        Ok(Project {
            id,
            name: name.to_string(),
            description: description.to_string(),
            network: network.to_string(),
            repository_url: repository_url.map(|s| s.to_string()),
            owner_id: owner_id.to_string(),
            created_at: now,
            updated_at: now,
        })
    }

    pub async fn list_projects(&self, limit: i64, offset: i64) -> AppResult<Vec<Project>> {
        let rows = sqlx::query(
            "SELECT id, name, description, network, repository_url, owner_id, created_at, updated_at FROM projects ORDER BY created_at DESC LIMIT ? OFFSET ?",
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::Database(e.to_string()))?;

        Ok(rows
            .into_iter()
            .map(|r| {
                let c_raw: String = r.get("created_at");
                let u_raw: String = r.get("updated_at");
                Project {
                    id: r.get("id"),
                    name: r.get("name"),
                    description: r.get("description"),
                    network: r.get("network"),
                    repository_url: r.get("repository_url"),
                    owner_id: r.get("owner_id"),
                    created_at: parse_dt(&c_raw),
                    updated_at: parse_dt(&u_raw),
                }
            })
            .collect())
    }

    pub async fn get_project(&self, id: &str) -> AppResult<Option<Project>> {
        let row = sqlx::query(
            "SELECT id, name, description, network, repository_url, owner_id, created_at, updated_at FROM projects WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::Database(e.to_string()))?;

        Ok(row.map(|r| {
            let c_raw: String = r.get("created_at");
            let u_raw: String = r.get("updated_at");
            Project {
                id: r.get("id"),
                name: r.get("name"),
                description: r.get("description"),
                network: r.get("network"),
                repository_url: r.get("repository_url"),
                owner_id: r.get("owner_id"),
                created_at: parse_dt(&c_raw),
                updated_at: parse_dt(&u_raw),
            }
        }))
    }

    // --- Contracts ---

    #[allow(clippy::too_many_arguments)]
    pub async fn create_contract(
        &self,
        project_id: &str,
        name: &str,
        language: &str,
        framework: &str,
        filename: &str,
        source_code: &str,
        source_sha256: &str,
        deployed_address: Option<&str>,
        chain_id: Option<i64>,
    ) -> AppResult<ContractRecord> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now();
        let now_str = now.to_rfc3339();
        sqlx::query(
            "INSERT INTO contracts (id, project_id, name, language, framework, filename, source_code, source_sha256, deployed_address, chain_id, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(project_id)
        .bind(name)
        .bind(language)
        .bind(framework)
        .bind(filename)
        .bind(source_code)
        .bind(source_sha256)
        .bind(deployed_address)
        .bind(chain_id)
        .bind(&now_str)
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::Database(e.to_string()))?;

        Ok(ContractRecord {
            id,
            project_id: project_id.to_string(),
            name: name.to_string(),
            language: language.to_string(),
            framework: framework.to_string(),
            filename: filename.to_string(),
            source_code: source_code.to_string(),
            source_sha256: source_sha256.to_string(),
            deployed_address: deployed_address.map(|s| s.to_string()),
            chain_id,
            created_at: now,
        })
    }

    pub async fn list_contracts(
        &self,
        project_id: Option<&str>,
        limit: i64,
        offset: i64,
    ) -> AppResult<Vec<ContractRecord>> {
        let rows = if let Some(pid) = project_id {
            sqlx::query(
                "SELECT id, project_id, name, language, framework, filename, source_code, source_sha256, deployed_address, chain_id, created_at FROM contracts WHERE project_id = ? ORDER BY created_at DESC LIMIT ? OFFSET ?",
            )
            .bind(pid)
            .bind(limit)
            .bind(offset)
            .fetch_all(&self.pool)
            .await
        } else {
            sqlx::query(
                "SELECT id, project_id, name, language, framework, filename, source_code, source_sha256, deployed_address, chain_id, created_at FROM contracts ORDER BY created_at DESC LIMIT ? OFFSET ?",
            )
            .bind(limit)
            .bind(offset)
            .fetch_all(&self.pool)
            .await
        }
        .map_err(|e| AppError::Database(e.to_string()))?;

        Ok(rows.into_iter().map(row_to_contract).collect())
    }

    pub async fn get_contract(&self, id: &str) -> AppResult<Option<ContractRecord>> {
        let row = sqlx::query(
            "SELECT id, project_id, name, language, framework, filename, source_code, source_sha256, deployed_address, chain_id, created_at FROM contracts WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::Database(e.to_string()))?;

        Ok(row.map(row_to_contract))
    }

    // --- Audit Logs ---

    pub async fn write_audit_log(
        &self,
        actor_id: Option<&str>,
        action: &str,
        resource_type: &str,
        resource_id: Option<&str>,
        details: &str,
    ) -> AppResult<AuditLogEntry> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now();
        let now_str = now.to_rfc3339();
        sqlx::query(
            "INSERT INTO audit_logs (id, actor_id, action, resource_type, resource_id, details, created_at) VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(actor_id)
        .bind(action)
        .bind(resource_type)
        .bind(resource_id)
        .bind(details)
        .bind(&now_str)
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::Database(e.to_string()))?;

        Ok(AuditLogEntry {
            id,
            actor_id: actor_id.map(|s| s.to_string()),
            action: action.to_string(),
            resource_type: resource_type.to_string(),
            resource_id: resource_id.map(|s| s.to_string()),
            details: details.to_string(),
            created_at: now,
        })
    }

    pub async fn list_audit_logs(&self, limit: i64) -> AppResult<Vec<AuditLogEntry>> {
        let rows = sqlx::query(
            "SELECT id, actor_id, action, resource_type, resource_id, details, created_at FROM audit_logs ORDER BY created_at DESC LIMIT ?",
        )
        .bind(limit)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::Database(e.to_string()))?;

        Ok(rows
            .into_iter()
            .map(|r| {
                let c_raw: String = r.get("created_at");
                AuditLogEntry {
                    id: r.get("id"),
                    actor_id: r.get("actor_id"),
                    action: r.get("action"),
                    resource_type: r.get("resource_type"),
                    resource_id: r.get("resource_id"),
                    details: r.get("details"),
                    created_at: parse_dt(&c_raw),
                }
            })
            .collect())
    }

    pub async fn table_counts(&self) -> AppResult<serde_json::Value> {
        let tables = [
            "users",
            "projects",
            "contracts",
            "audit_jobs",
            "findings",
            "dependencies",
            "proxy_observations",
            "oracle_observations",
            "invariants",
            "simulation_runs",
            "monitored_addresses",
            "transaction_events",
            "forensic_relationships",
            "incidents",
            "patch_proposals",
        ];
        let mut map = serde_json::Map::new();
        for t in tables {
            let query = format!("SELECT COUNT(*) as cnt FROM {t}");
            let row = sqlx::query(&query)
                .fetch_one(&self.pool)
                .await
                .map_err(|e| AppError::Database(e.to_string()))?;
            let cnt: i64 = row.get("cnt");
            map.insert(t.to_string(), serde_json::Value::from(cnt));
        }
        Ok(serde_json::Value::Object(map))
    }
}

fn parse_dt(raw: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(raw)
        .map(|dt| dt.with_timezone(&Utc))
        .unwrap_or_else(|_| Utc::now())
}

fn row_to_contract(r: sqlx::sqlite::SqliteRow) -> ContractRecord {
    let c_raw: String = r.get("created_at");
    ContractRecord {
        id: r.get("id"),
        project_id: r.get("project_id"),
        name: r.get("name"),
        language: r.get("language"),
        framework: r.get("framework"),
        filename: r.get("filename"),
        source_code: r.get("source_code"),
        source_sha256: r.get("source_sha256"),
        deployed_address: r.get("deployed_address"),
        chain_id: r.get("chain_id"),
        created_at: parse_dt(&c_raw),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_sqlite_migrations_and_crud() {
        let db = Database::connect("sqlite::memory:").await.unwrap();
        db.health_check().await.unwrap();
        let user = db
            .create_user("alice@aegis.local", "Alice", "hash", "ADMIN")
            .await
            .unwrap();
        let proj = db
            .create_project("Vault Protocol", "Core vault", "ethereum-sepolia", None, &user.id)
            .await
            .unwrap();
        let listed = db.list_projects(10, 0).await.unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].id, proj.id);

        let summary = db.findings_summary().await.unwrap();
        assert_eq!(summary["total"], 0);

        let deleted = db.delete_project(&proj.id).await.unwrap();
        assert_eq!(deleted, 1);
        assert!(db.list_projects(10, 0).await.unwrap().is_empty());
    }
}
