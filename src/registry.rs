use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Project {
    pub id: Option<i64>,
    pub name: String,
    pub path: String,
    pub git_remote: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Service {
    pub id: Option<i64>,
    pub project_id: i64,
    pub name: String,
    pub category: String,
    pub container_port: u16,
    pub protocol: String,
    pub tags: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Allocation {
    pub id: Option<i64>,
    pub service_id: i64,
    pub host_port: u16,
    pub status: AllocationStatus,
    pub created_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum AllocationStatus {
    Active,
    Reserved,
    Expired,
}

pub struct Registry {
    conn: Connection,
}

impl Registry {
    pub fn new() -> Result<Self> {
        let db_path = Self::db_path()?;
        
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let conn = Connection::open(&db_path)?;
        let registry = Self { conn };
        registry.init_tables()?;
        Ok(registry)
    }

    fn db_path() -> Result<PathBuf> {
        let home = dirs::home_dir()
            .context("Could not determine home directory")?;
        Ok(home.join(".portmgr").join("registry.db"))
    }

    fn init_tables(&self) -> Result<()> {
        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS projects (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                path TEXT NOT NULL UNIQUE,
                git_remote TEXT,
                created_at TEXT NOT NULL
            )",
            [],
        )?;

        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS services (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                project_id INTEGER NOT NULL,
                name TEXT NOT NULL,
                category TEXT NOT NULL,
                container_port INTEGER NOT NULL,
                protocol TEXT NOT NULL DEFAULT 'tcp',
                tags TEXT NOT NULL DEFAULT '[]',
                FOREIGN KEY (project_id) REFERENCES projects (id)
            )",
            [],
        )?;

        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS allocations (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                service_id INTEGER NOT NULL,
                host_port INTEGER NOT NULL UNIQUE,
                status TEXT NOT NULL,
                created_at TEXT NOT NULL,
                expires_at TEXT,
                FOREIGN KEY (service_id) REFERENCES services (id)
            )",
            [],
        )?;

        Ok(())
    }

    pub fn create_project(&mut self, project: &Project) -> Result<i64> {
        let _id = self.conn.execute(
            "INSERT INTO projects (name, path, git_remote, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![
                project.name,
                project.path,
                project.git_remote,
                project.created_at.to_rfc3339()
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn get_project_by_path(&self, path: &str) -> Result<Option<Project>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, path, git_remote, created_at FROM projects WHERE path = ?1"
        )?;

        let project = stmt.query_row(params![path], |row| {
            Ok(Project {
                id: Some(row.get(0)?),
                name: row.get(1)?,
                path: row.get(2)?,
                git_remote: row.get(3)?,
                created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(4)?)
                    .unwrap()
                    .with_timezone(&Utc),
            })
        });

        match project {
            Ok(p) => Ok(Some(p)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    pub fn create_service(&mut self, service: &Service) -> Result<i64> {
        let tags_json = serde_json::to_string(&service.tags)?;
        
        self.conn.execute(
            "INSERT INTO services (project_id, name, category, container_port, protocol, tags) 
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                service.project_id,
                service.name,
                service.category,
                service.container_port,
                service.protocol,
                tags_json
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn get_services_by_project(&self, project_id: i64) -> Result<Vec<Service>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, project_id, name, category, container_port, protocol, tags 
             FROM services WHERE project_id = ?1"
        )?;

        let services = stmt.query_map(params![project_id], |row| {
            let tags_json: String = row.get(6)?;
            let tags: Vec<String> = serde_json::from_str(&tags_json).unwrap_or_default();
            
            Ok(Service {
                id: Some(row.get(0)?),
                project_id: row.get(1)?,
                name: row.get(2)?,
                category: row.get(3)?,
                container_port: row.get(4)?,
                protocol: row.get(5)?,
                tags,
            })
        })?;

        let mut result = Vec::new();
        for service in services {
            result.push(service?);
        }
        Ok(result)
    }

    pub fn create_allocation(&mut self, allocation: &Allocation) -> Result<i64> {
        let status_str = match allocation.status {
            AllocationStatus::Active => "active",
            AllocationStatus::Reserved => "reserved",
            AllocationStatus::Expired => "expired",
        };

        self.conn.execute(
            "INSERT INTO allocations (service_id, host_port, status, created_at, expires_at) 
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                allocation.service_id,
                allocation.host_port,
                status_str,
                allocation.created_at.to_rfc3339(),
                allocation.expires_at.map(|dt| dt.to_rfc3339())
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn get_allocated_ports(&self) -> Result<Vec<u16>> {
        let mut stmt = self.conn.prepare(
            "SELECT host_port FROM allocations WHERE status IN ('active', 'reserved')"
        )?;

        let ports = stmt.query_map([], |row| {
            Ok(row.get::<_, u16>(0)?)
        })?;

        let mut result = Vec::new();
        for port in ports {
            result.push(port?);
        }
        Ok(result)
    }

    pub fn get_allocations_by_project(&self, project_id: i64) -> Result<Vec<(Service, Allocation)>> {
        let mut stmt = self.conn.prepare(
            "SELECT s.id, s.project_id, s.name, s.category, s.container_port, s.protocol, s.tags,
                    a.id, a.service_id, a.host_port, a.status, a.created_at, a.expires_at
             FROM services s
             JOIN allocations a ON s.id = a.service_id
             WHERE s.project_id = ?1 AND a.status IN ('active', 'reserved')"
        )?;

        let results = stmt.query_map(params![project_id], |row| {
            let tags_json: String = row.get(6)?;
            let tags: Vec<String> = serde_json::from_str(&tags_json).unwrap_or_default();
            
            let service = Service {
                id: Some(row.get(0)?),
                project_id: row.get(1)?,
                name: row.get(2)?,
                category: row.get(3)?,
                container_port: row.get(4)?,
                protocol: row.get(5)?,
                tags,
            };

            let status_str: String = row.get(10)?;
            let status = match status_str.as_str() {
                "active" => AllocationStatus::Active,
                "reserved" => AllocationStatus::Reserved,
                "expired" => AllocationStatus::Expired,
                _ => AllocationStatus::Active,
            };

            let allocation = Allocation {
                id: Some(row.get(7)?),
                service_id: row.get(8)?,
                host_port: row.get(9)?,
                status,
                created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(11)?)
                    .unwrap()
                    .with_timezone(&Utc),
                expires_at: row.get::<_, Option<String>>(12)?
                    .map(|s| DateTime::parse_from_rfc3339(&s).unwrap().with_timezone(&Utc)),
            };

            Ok((service, allocation))
        })?;

        let mut result = Vec::new();
        for item in results {
            result.push(item?);
        }
        Ok(result)
    }
}