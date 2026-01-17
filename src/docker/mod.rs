pub mod manager;
pub mod image_builder;
pub mod traefik;
pub mod database;

pub use manager::DockerManager;
pub use image_builder::DockerImageBuilder;
pub use traefik::TraefikManager;
pub use database::{DatabaseManager, DatabaseConfig, DatabaseType};
pub use config::{EnhancedDockerConfig, StackConfig, FileDeployer, EnvLoader};

/// Docker deployment configuration
#[derive(Debug, Clone)]
pub struct DockerConfig {
    pub image: Option<String>,           // Custom Docker image
    pub dockerfile: Option<String>,       // Path to Dockerfile
    pub build_context: Option<String>,    // Build context directory
    pub stack_type: Option<String>,       // Stack type for default images
    pub port: u16,                     // Internal port
    pub environment_vars: std::collections::HashMap<String, String>,
    pub volumes: Vec<String>,            // Volume mappings
    pub networks: Vec<String>,            // Network connections
    pub restart_policy: String,           // Restart policy
    pub memory_limit: Option<String>,     // Memory limit
    pub cpu_limit: Option<String>,       // CPU limit
}

impl Default for DockerConfig {
    fn default() -> Self {
        Self {
            image: None,
            dockerfile: None,
            build_context: None,
            stack_type: None,
            port: 3000,
            environment_vars: std::collections::HashMap::new(),
            volumes: Vec::new(),
            networks: vec!["traefik-net".to_string()],
            restart_policy: "unless-stopped".to_string(),
            memory_limit: None,
            cpu_limit: None,
        }
    }
}

/// Container deployment result
#[derive(Debug, Clone)]
pub struct DeploymentResult {
    pub success: bool,
    pub container_id: String,
    pub container_name: String,
    public_url: String,
    pub duration: std::time::Duration,
    pub logs: Vec<String>,
    pub error_message: Option<String>,
}

impl DeploymentResult {
    pub fn success(
        container_id: String,
        container_name: String,
        public_url: String,
        duration: std::time::Duration,
        logs: Vec<String>,
    ) -> Self {
        Self {
            success: true,
            container_id,
            container_name,
            public_url,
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
            public_url: String::new(),
            duration,
            logs,
            error_message: Some(error),
        }
    }
}

/// Predefined Docker images for different stacks
pub struct DockerImages;

impl DockerImages {
    pub fn get_image_for_stack(stack: &str) -> Option<String> {
        match stack {
            "laravel" => Some("php:8.2-apache".to_string()),
            "next-js" => Some("node:18-alpine".to_string()),
            "nuxt-js" => Some("node:18-alpine".to_string()),
            "react" => Some("nginx:alpine".to_string()),
            "vue" => Some("nginx:alpine".to_string()),
            "angular" => Some("nginx:alpine".to_string()),
            "svelte" => Some("nginx:alpine".to_string()),
            "express" => Some("node:18-alpine".to_string()),
            "nest-js" => Some("node:18-alpine".to_string()),
            "django" => Some("python:3.11-slim".to_string()),
            "flask" => Some("python:3.11-slim".to_string()),
            "fast-api" => Some("python:3.11-slim".to_string()),
            "html-css-js" => Some("nginx:alpine".to_string()),
            _ => None,
        }
    }

    pub fn get_default_port_for_stack(stack: &str) -> u16 {
        match stack {
            "laravel" => 80,
            "next-js" => 3000,
            "nuxt-js" => 3000,
            "react" => 80,
            "vue" => 80,
            "angular" => 80,
            "svelte" => 80,
            "express" => 3000,
            "nest-js" => 3000,
            "django" => 8000,
            "flask" => 5000,
            "fast-api" => 8000,
            "html-css-js" => 80,
            _ => 3000,
        }
    }

    pub fn get_build_commands_for_stack(stack: &str) -> Vec<String> {
        match stack {
            "laravel" => vec![
                "composer install --no-dev --optimize-autoloader".to_string(),
                "php artisan config:cache".to_string(),
                "php artisan route:cache".to_string(),
            ],
            "next-js" => vec![
                "npm install".to_string(),
                "npm run build".to_string(),
            ],
            "nuxt-js" => vec![
                "npm install".to_string(),
                "npm run build".to_string(),
            ],
            "react" => vec![
                "npm install".to_string(),
                "npm run build".to_string(),
            ],
            "vue" => vec![
                "npm install".to_string(),
                "npm run build".to_string(),
            ],
            "angular" => vec![
                "npm install".to_string(),
                "npm run build".to_string(),
            ],
            "svelte" => vec![
                "npm install".to_string(),
                "npm run build".to_string(),
            ],
            "express" => vec![
                "npm install".to_string(),
            ],
            "nest-js" => vec![
                "npm install".to_string(),
                "npm run build".to_string(),
            ],
            "django" => vec![
                "pip install -r requirements.txt".to_string(),
                "python manage.py collectstatic --noinput".to_string(),
            ],
            "flask" => vec![
                "pip install -r requirements.txt".to_string(),
            ],
            "fast-api" => vec![
                "pip install -r requirements.txt".to_string(),
            ],
            "html-css-js" => vec![],
            _ => vec![],
        }
    }
}
