use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};
use serde::{Deserialize, Serialize};

/// Backup manager for containers and databases
pub struct BackupManager {
    backup_configs: HashMap<String, BackupConfig>,
    backup_history: Vec<BackupRecord>,
}

impl BackupManager {
    /// Create a new backup manager
    pub fn new() -> Self {
        Self {
            backup_configs: HashMap::new(),
            backup_history: Vec::new(),
        }
    }

    /// Add backup configuration for a resource
    pub fn add_backup_config(&mut self, resource_id: &str, config: BackupConfig) {
        self.backup_configs.insert(resource_id.to_string(), config);
    }

    /// Create a backup for a resource
    pub fn create_backup(&mut self, resource_id: &str) -> Result<BackupRecord, Box<dyn std::error::Error>> {
        let config = self.backup_configs.get(resource_id)
            .ok_or("No backup configuration found for resource")?;

        println!("💾 Creating backup for: {}", resource_id);

        let backup_id = format!("backup-{}-{}", 
            resource_id,
            SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs());

        let backup_record = BackupRecord {
            id: backup_id.clone(),
            resource_id: resource_id.to_string(),
            backup_type: config.backup_type.clone(),
            status: BackupStatus::Running,
            created_at: SystemTime::now(),
            completed_at: None,
            size_bytes: 0,
            location: config.backup_location.clone(),
            error_message: None,
        };

        // Execute backup based on resource type
        let result = match config.backup_type {
            BackupType::Database => self.backup_database(resource_id, &config),
            BackupType::Container => self.backup_container(resource_id, &config),
            BackupType::Volume => self.backup_volume(resource_id, &config),
        };

        let mut completed_record = backup_record;
        match result {
            Ok(size) => {
                completed_record.status = BackupStatus::Completed;
                completed_record.completed_at = Some(SystemTime::now());
                completed_record.size_bytes = size;
                println!("✅ Backup completed: {} ({} bytes)", backup_id, size);
            }
            Err(e) => {
                completed_record.status = BackupStatus::Failed;
                completed_record.error_message = Some(format!("Backup failed: {}", e));
                println!("❌ Backup failed: {}", e);
            }
        }

        self.backup_history.push(completed_record.clone());
        Ok(completed_record)
    }

    /// Backup a database
    fn backup_database(&self, resource_id: &str, config: &BackupConfig) -> Result<u64, Box<dyn std::error::Error>> {
        use std::process::Command;

        // Determine database type and create appropriate backup
        if resource_id.contains("postgres") {
            let output = Command::new("docker")
                .args(&["exec", resource_id, "pg_dump", "-U", "letsdeploy_user", "letsdeploy_db"])
                .output()?;

            if output.status.success() {
                let backup_file = format!("{}/{}_{}.sql", 
                    config.backup_location, 
                    resource_id,
                    SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs());
                
                std::fs::write(&backup_file, &output.stdout)?;
                let size = std::fs::metadata(&backup_file)?.len();
                return Ok(size);
            }
        } else if resource_id.contains("mysql") {
            let output = Command::new("docker")
                .args(&["exec", resource_id, "mysqldump", "-u", "letsdeploy_user", "-psecure_password_123", "letsdeploy_db"])
                .output()?;

            if output.status.success() {
                let backup_file = format!("{}/{}_{}.sql", 
                    config.backup_location, 
                    resource_id,
                    SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs());
                
                std::fs::write(&backup_file, &output.stdout)?;
                let size = std::fs::metadata(&backup_file)?.len();
                return Ok(size);
            }
        }

        Err("Database backup failed".into())
    }

    /// Backup a container
    fn backup_container(&self, resource_id: &str, config: &BackupConfig) -> Result<u64, Box<dyn std::error::Error>> {
        use std::process::Command;

        // Create container snapshot
        let output = Command::new("docker")
            .args(&["commit", resource_id, format!("{}:backup", resource_id)])
            .output()?;

        if output.status.success() {
            // Save container as tar archive
            let backup_file = format!("{}/{}_{}.tar", 
                config.backup_location, 
                resource_id,
                SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs());

            let save_output = Command::new("docker")
                .args(&["save", "-o", &backup_file, format!("{}:backup", resource_id)])
                .output()?;

            if save_output.status.success() {
                let size = std::fs::metadata(&backup_file)?.len();
                
                // Clean up temporary image
                let _ = Command::new("docker")
                    .args(&["rmi", format!("{}:backup", resource_id)])
                    .output();

                return Ok(size);
            }
        }

        Err("Container backup failed".into())
    }

    /// Backup a volume
    fn backup_volume(&self, resource_id: &str, config: &BackupConfig) -> Result<u64, Box<dyn std::error::Error>> {
        use std::process::Command;

        // Create temporary container to backup volume
        let temp_container = format!("backup-{}", resource_id);
        
        let output = Command::new("docker")
            .args(&["run", "--rm", "-v", format!("{}:/data", resource_id), "-v", format!("{}:/backup", config.backup_location), "alpine", "tar", "czf", format!("/backup/{}_{}.tar.gz", resource_id, SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs()), "-C", "/data", "."])
            .output()?;

        if output.status.success() {
            // Find the created backup file
            let backup_files = std::fs::read_dir(&config.backup_location)?;
            for file in backup_files {
                let file = file?;
                let path = file.path();
                if let Some(filename) = path.file_name().and_then(|n| n.to_str()) {
                    if filename.contains(resource_id) && filename.ends_with(".tar.gz") {
                        let size = std::fs::metadata(&path)?.len();
                        return Ok(size);
                    }
                }
            }
        }

        Err("Volume backup failed".into())
    }

    /// List all backups for a resource
    pub fn list_backups(&self, resource_id: &str) -> Vec<&BackupRecord> {
        self.backup_history
            .iter()
            .filter(|b| b.resource_id == resource_id)
            .collect()
    }

    /// Get backup record by ID
    pub fn get_backup(&self, backup_id: &str) -> Option<&BackupRecord> {
        self.backup_history.iter().find(|b| b.id == backup_id)
    }

    /// Delete old backups based on retention policy
    pub fn cleanup_old_backups(&mut self, resource_id: &str) -> Result<usize, Box<dyn std::error::Error>> {
        let config = self.backup_configs.get(resource_id)
            .ok_or("No backup configuration found")?;

        let mut deleted_count = 0;
        let mut backups_to_keep = Vec::new();

        // Sort backups by creation time (newest first)
        let mut resource_backups: Vec<_> = self.backup_history
            .iter()
            .filter(|b| b.resource_id == resource_id && b.status == BackupStatus::Completed)
            .collect();

        resource_backups.sort_by(|a, b| b.created_at.cmp(&a.created_at));

        // Keep the most recent backups up to retention limit
        for (i, backup) in resource_backups.iter().enumerate() {
            if i < config.retention_count as usize {
                backups_to_keep.push(backup.id.clone());
            } else {
                // Delete old backup file
                if let Err(e) = std::fs::remove_file(&backup.location) {
                    println!("Warning: Failed to delete backup file {}: {}", backup.location, e);
                } else {
                    deleted_count += 1;
                }
            }
        }

        // Remove deleted backups from history
        self.backup_history.retain(|b| {
            b.resource_id != resource_id || backups_to_keep.contains(&b.id)
        });

        Ok(deleted_count)
    }

    /// Schedule automatic backups
    pub fn schedule_backups(&mut self) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        let mut scheduled_backups = Vec::new();

        for (resource_id, config) in &self.backup_configs {
            if config.auto_backup {
                // Check if backup is needed based on schedule
                if self.should_create_backup(resource_id, config) {
                    let backup = self.create_backup(resource_id)?;
                    scheduled_backups.push(backup.id);
                }
            }
        }

        Ok(scheduled_backups)
    }

    /// Check if backup should be created based on schedule
    fn should_create_backup(&self, resource_id: &str, config: &BackupConfig) -> bool {
        let last_backup = self.backup_history
            .iter()
            .filter(|b| b.resource_id == resource_id && b.status == BackupStatus::Completed)
            .max_by(|a, b| a.created_at.cmp(&b.created_at));

        if let Some(last) = last_backup {
            let time_since_last = SystemTime::now().duration_since(last.created_at).unwrap_or_default();
            time_since_last.as_secs() >= config.backup_interval_seconds
        } else {
            true // No backup exists, create one
        }
    }
}

/// Backup configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupConfig {
    pub backup_type: BackupType,
    pub backup_location: String,
    pub auto_backup: bool,
    pub backup_interval_seconds: u64,
    pub retention_count: u32,
    pub compression: bool,
}

/// Backup types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BackupType {
    Database,
    Container,
    Volume,
}

/// Backup record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupRecord {
    pub id: String,
    pub resource_id: String,
    pub backup_type: BackupType,
    pub status: BackupStatus,
    pub created_at: SystemTime,
    pub completed_at: Option<SystemTime>,
    pub size_bytes: u64,
    pub location: String,
    pub error_message: Option<String>,
}

/// Backup status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BackupStatus {
    Running,
    Completed,
    Failed,
}

impl Default for BackupConfig {
    fn default() -> Self {
        Self {
            backup_type: BackupType::Database,
            backup_location: "./backups".to_string(),
            auto_backup: true,
            backup_interval_seconds: 86400, // 24 hours
            retention_count: 7, // Keep 7 backups
            compression: true,
        }
    }
}

impl Default for BackupManager {
    fn default() -> Self {
        Self::new()
    }
}
