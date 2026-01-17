use std::process::Command;
use std::collections::HashMap;

/// Database types supported
#[derive(Debug, Clone, PartialEq)]
pub enum DatabaseType {
    PostgreSQL,
    MySQL,
}

impl DatabaseType {
    pub fn image_name(&self) -> &'static str {
        match self {
            DatabaseType::PostgreSQL => "postgres:18",
            DatabaseType::MySQL => "mysql:latest",
        }
    }

    pub fn default_port(&self) -> u16 {
        match self {
            DatabaseType::PostgreSQL => 5432,
            DatabaseType::MySQL => 3306,
        }
    }

    pub fn container_name_prefix(&self) -> &'static str {
        match self {
            DatabaseType::PostgreSQL => "ld-postgres",
            DatabaseType::MySQL => "ld-mysql",
        }
    }

    pub fn env_vars(&self, db_name: &str, db_user: &str, db_password: &str) -> Vec<(String, String)> {
        match self {
            DatabaseType::PostgreSQL => vec![
                ("POSTGRES_DB".to_string(), db_name.to_string()),
                ("POSTGRES_USER".to_string(), db_user.to_string()),
                ("POSTGRES_PASSWORD".to_string(), db_password.to_string()),
            ],
            DatabaseType::MySQL => vec![
                ("MYSQL_DATABASE".to_string(), db_name.to_string()),
                ("MYSQL_USER".to_string(), db_user.to_string()),
                ("MYSQL_PASSWORD".to_string(), db_password.to_string()),
                ("MYSQL_ROOT_PASSWORD".to_string(), format!("{}-root", db_password)),
            ],
        }
    }
}

/// Database configuration
#[derive(Debug, Clone)]
pub struct DatabaseConfig {
    pub db_type: DatabaseType,
    pub db_name: String,
    pub db_user: String,
    pub db_password: String,
    pub container_name: Option<String>,
    pub data_volume: Option<String>,
    pub memory_limit: Option<String>,
    pub cpu_limit: Option<String>,
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            db_type: DatabaseType::PostgreSQL,
            db_name: "letsdeploy_db".to_string(),
            db_user: "letsdeploy_user".to_string(),
            db_password: "secure_password_123".to_string(),
            container_name: None,
            data_volume: None,
            memory_limit: Some("512m".to_string()),
            cpu_limit: Some("0.5".to_string()),
        }
    }
}

/// Database creation result
#[derive(Debug, Clone)]
pub struct DatabaseResult {
    pub success: bool,
    pub container_id: String,
    pub container_name: String,
    pub connection_string: String,
    pub host: String,
    pub port: u16,
    pub database_name: String,
    pub username: String,
    pub password: String,
    pub duration: std::time::Duration,
    pub logs: Vec<String>,
    pub error_message: Option<String>,
}

impl DatabaseResult {
    pub fn success(
        container_id: String,
        container_name: String,
        connection_string: String,
        host: String,
        port: u16,
        database_name: String,
        username: String,
        password: String,
        duration: std::time::Duration,
        logs: Vec<String>,
    ) -> Self {
        Self {
            success: true,
            container_id,
            container_name,
            connection_string,
            host,
            port,
            database_name,
            username,
            password,
            duration,
            logs,
            error_message: None,
        }
    }

    pub fn failure(
        error: String,
        duration: std::time::Duration,
        logs: Vec<String>,
    ) -> Self {
        Self {
            success: false,
            container_id: String::new(),
            container_name: String::new(),
            connection_string: String::new(),
            host: String::new(),
            port: 0,
            database_name: String::new(),
            username: String::new(),
            password: String::new(),
            duration,
            logs,
            error_message: Some(error),
        }
    }
}

/// Manages database containers
pub struct DatabaseManager {
    docker_available: bool,
}

impl DatabaseManager {
    /// Create a new database manager
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let docker_available = Self::check_docker_availability()?;
        
        if !docker_available {
            return Err("Docker is not available or not running".into());
        }

        Ok(Self { docker_available })
    }

    /// Check if Docker is available
    fn check_docker_availability() -> Result<bool, Box<dyn std::error::Error>> {
        let output = Command::new("docker")
            .arg("--version")
            .output()?;

        Ok(output.status.success())
    }

    /// Create a database container
    pub fn create_database(&self, config: DatabaseConfig) -> Result<DatabaseResult, Box<dyn std::error::Error>> {
        let start_time = std::time::Instant::now();
        let mut logs = Vec::new();

        let container_name = config.container_name.clone().unwrap_or_else(|| {
            format!("{}-{}", 
                config.db_type.container_name_prefix(), 
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs()
            )
        });

        logs.push(format!("🗄️ Creating {} database", config.db_type.image_name()));
        logs.push(format!("📦 Container name: {}", container_name));

        // Check if database already exists
        if self.database_exists(&container_name)? {
            return Ok(DatabaseResult::failure(
                format!("Database container '{}' already exists", container_name),
                start_time.elapsed(),
                logs,
            ));
        }

        // Pull database image
        logs.push(format!("📥 Pulling image: {}", config.db_type.image_name()));
        self.pull_image(config.db_type.image_name(), &mut logs)?;

        // Create data volume if specified
        let data_volume = config.data_volume.clone().unwrap_or_else(|| {
            format!("{}-data", container_name)
        });

        // Create volume if it doesn't exist
        self.create_volume(&data_volume, &mut logs)?;

        // Build Docker command
        let mut docker_args = vec![
            "run".to_string(),
            "-d".to_string(),
            "--name".to_string(),
            container_name.clone(),
            format!("--restart=unless-stopped"),
        ];

        // Add environment variables
        for (key, value) in config.db_type.env_vars(&config.db_name, &config.db_user, &config.db_password) {
            docker_args.push("-e".to_string());
            docker_args.push(format!("{}={}", key, value));
        }

        // Add volume mapping
        docker_args.push("-v".to_string());
        docker_args.push(format!("{}:/var/lib/{}", data_volume, 
            match config.db_type {
                DatabaseType::PostgreSQL => "postgresql/data",
                DatabaseType::MySQL => "mysql",
            }
        ));

        // Add resource limits
        if let Some(memory) = &config.memory_limit {
            docker_args.push("--memory".to_string());
            docker_args.push(memory.clone());
        }

        if let Some(cpu) = &config.cpu_limit {
            docker_args.push("--cpus".to_string());
            docker_args.push(cpu.clone());
        }

        // Add network
        docker_args.push("--network".to_string());
        docker_args.push("traefik-net".to_string());

        // Add port mapping
        docker_args.push("-p".to_string());
        docker_args.push(format!("{}:{}", config.db_type.default_port(), config.db_type.default_port()));

        // Add image
        docker_args.push(config.db_type.image_name().to_string());

        logs.push(format!("🚀 Running: docker {}", docker_args.join(" ")));

        // Execute Docker command
        let output = Command::new("docker")
            .args(&docker_args)
            .output()?;

        logs.push(String::from_utf8_lossy(&output.stdout).to_string());

        if !output.status.success() {
            let error = String::from_utf8_lossy(&output.stderr);
            logs.push(format!("❌ Database creation failed: {}", error));
            return Ok(DatabaseResult::failure(
                format!("Database creation failed: {}", error),
                start_time.elapsed(),
                logs,
            ));
        }

        // Wait for database to be ready
        logs.push("⏳ Waiting for database to be ready...".to_string());
        std::thread::sleep(std::time::Duration::from_secs(10));

        let container_id = String::from_utf8_lossy(&output.stdout).trim().to_string();
        let connection_string = self.generate_connection_string(&config, &container_name);
        let host = format!("{}.localhost", container_name);

        logs.push("✅ Database created successfully".to_string());

        Ok(DatabaseResult::success(
            container_id,
            container_name,
            connection_string,
            host,
            config.db_type.default_port(),
            config.db_name.clone(),
            config.db_user.clone(),
            config.db_password.clone(),
            start_time.elapsed(),
            logs,
        ))
    }

    /// Pull Docker image
    fn pull_image(&self, image: &str, logs: &mut Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
        let output = Command::new("docker")
            .args(&["pull", image])
            .output()?;

        logs.push(String::from_utf8_lossy(&output.stdout).to_string());

        if !output.status.success() {
            let error = String::from_utf8_lossy(&output.stderr);
            logs.push(format!("❌ Pull failed: {}", error));
            return Err(format!("Docker pull failed: {}", error).into());
        }

        logs.push("✅ Image pulled successfully".to_string());
        Ok(())
    }

    /// Create Docker volume
    fn create_volume(&self, volume_name: &str, logs: &mut Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
        // Check if volume already exists
        let check_output = Command::new("docker")
            .args(&["volume", "ls", "-q", volume_name])
            .output()?;

        if check_output.status.success() && !check_output.stdout.is_empty() {
            logs.push(format!("ℹ️  Volume '{}' already exists", volume_name));
            return Ok(());
        }

        logs.push(format!("📦 Creating volume: {}", volume_name));

        let output = Command::new("docker")
            .args(&["volume", "create", volume_name])
            .output()?;

        logs.push(String::from_utf8_lossy(&output.stdout).to_string());

        if !output.status.success() {
            let error = String::from_utf8_lossy(&output.stderr);
            logs.push(format!("❌ Volume creation failed: {}", error));
            return Err(format!("Volume creation failed: {}", error).into());
        }

        logs.push("✅ Volume created successfully".to_string());
        Ok(())
    }

    /// Check if database container exists
    fn database_exists(&self, container_name: &str) -> Result<bool, Box<dyn std::error::Error>> {
        let output = Command::new("docker")
            .args(&["ps", "-q", "-f", format!("name={}", container_name)])
            .output()?;

        Ok(!output.stdout.is_empty())
    }

    /// Generate connection string
    fn generate_connection_string(&self, config: &DatabaseConfig, container_name: &str) -> String {
        match config.db_type {
            DatabaseType::PostgreSQL => {
                format!("postgresql://{}:{}@{}:{}/{}",
                    config.db_user,
                    config.db_password,
                    container_name,
                    config.db_type.default_port(),
                    config.db_name
                )
            }
            DatabaseType::MySQL => {
                format!("mysql://{}:{}@{}:{}/{}",
                    config.db_user,
                    config.db_password,
                    container_name,
                    config.db_type.default_port(),
                    config.db_name
                )
            }
        }
    }

    /// List all database containers
    pub fn list_databases(&self) -> Result<Vec<DatabaseInfo>, Box<dyn std::error::Error>> {
        let output = Command::new("docker")
            .args(&["ps", "--filter", "label=letsdeploy.database", "--format", "json"])
            .output()?;

        if !output.status.success() {
            return Err("Failed to list database containers".into());
        }

        let json_output = String::from_utf8_lossy(&output.stdout);
        let containers: Vec<serde_json::Value> = serde_json::from_str(&json_output)?;

        let mut databases = Vec::new();

        for container in containers {
            if let Some(container_obj) = container.as_object() {
                let names = container_obj.get("Names")
                    .and_then(|n| n.as_array())
                    .and_then(|arr| arr.first())
                    .and_then(|s| s.as_str())
                    .unwrap_or("")
                    .to_string();

                let id = container_obj.get("ID")
                    .and_then(|i| i.as_str())
                    .unwrap_or("")
                    .to_string();

                let image = container_obj.get("Image")
                    .and_then(|i| i.as_str())
                    .unwrap_or("")
                    .to_string();

                let status = container_obj.get("State")
                    .and_then(|s| s.as_str())
                    .unwrap_or("")
                    .to_string();

                let db_type = if image.contains("postgres") {
                    DatabaseType::PostgreSQL
                } else if image.contains("mysql") {
                    DatabaseType::MySQL
                } else {
                    DatabaseType::PostgreSQL // Default
                };

                databases.push(DatabaseInfo {
                    container_name: names,
                    container_id: id,
                    db_type,
                    image,
                    status,
                });
            }
        }

        Ok(databases)
    }

    /// Delete a database container
    pub fn delete_database(&self, container_name: &str, delete_volume: bool) -> Result<(), Box<dyn std::error::Error>> {
        println!("🗑️ Deleting database: {}", container_name);

        // Stop container
        let stop_output = Command::new("docker")
            .args(&["stop", container_name])
            .output()?;

        if !stop_output.status.success() {
            let error = String::from_utf8_lossy(&stop_output.stderr);
            return Err(format!("Failed to stop database: {}", error).into());
        }

        // Remove container
        let rm_output = Command::new("docker")
            .args(&["rm", container_name])
            .output()?;

        if !rm_output.status.success() {
            let error = String::from_utf8_lossy(&rm_output.stderr);
            return Err(format!("Failed to remove database: {}", error).into());
        }

        // Remove volume if requested
        if delete_volume {
            let volume_name = format!("{}-data", container_name);
            let volume_rm_output = Command::new("docker")
                .args(&["volume", "rm", &volume_name])
                .output();

            match volume_rm_output {
                Ok(output) if output.status.success() => {
                    println!("✅ Database volume removed: {}", volume_name);
                }
                _ => {
                    println!("⚠️  Failed to remove volume: {}", volume_name);
                }
            }
        }

        println!("✅ Database deleted successfully");
        Ok(())
    }

    /// Get database connection info
    pub fn get_connection_info(&self, container_name: &str) -> Result<Option<DatabaseConnectionInfo>, Box<dyn std::error::Error>> {
        let output = Command::new("docker")
            .args(&["inspect", container_name])
            .output()?;

        if !output.status.success() {
            return Ok(None);
        }

        let json_output = String::from_utf8_lossy(&output.stdout);
        let container_data: Vec<serde_json::Value> = serde_json::from_str(&json_output)?;

        if let Some(container_obj) = container_data.first() {
            let env_vars = container_obj.get("Config")
                .and_then(|c| c.as_array())
                .and_then(|arr| arr.first())
                .and_then(|first| first.get("Env"))
                .and_then(|e| e.as_array());

            let mut db_info = DatabaseConnectionInfo {
                container_name: container_name.to_string(),
                host: format!("{}.localhost", container_name),
                port: 5432, // Default
                database_name: None,
                username: None,
                password: None,
            };

            if let Some(env_array) = env_vars {
                for env_var in env_array {
                    if let Some(env_str) = env_var.as_str() {
                        if let Some((key, value)) = env_str.split_once('=') {
                            match key {
                                "POSTGRES_DB" | "MYSQL_DATABASE" => db_info.database_name = Some(value.to_string()),
                                "POSTGRES_USER" | "MYSQL_USER" => db_info.username = Some(value.to_string()),
                                "POSTGRES_PASSWORD" | "MYSQL_PASSWORD" => db_info.password = Some(value.to_string()),
                                _ => {}
                            }
                        }
                    }
                }
            }

            // Determine port from image
            if let Some(image) = container_obj.get("Config").and_then(|c| c.get("Image")).and_then(|i| i.as_str()) {
                db_info.port = if image.contains("postgres") { 5432 } else { 3306 };
            }

            return Ok(Some(db_info));
        }

        Ok(None)
    }
}

/// Information about a database container
#[derive(Debug, Clone)]
pub struct DatabaseInfo {
    pub container_name: String,
    pub container_id: String,
    pub db_type: DatabaseType,
    pub image: String,
    pub status: String,
}

/// Database connection information
#[derive(Debug, Clone)]
pub struct DatabaseConnectionInfo {
    pub container_name: String,
    pub host: String,
    pub port: u16,
    pub database_name: Option<String>,
    pub username: Option<String>,
    pub password: Option<String>,
}
