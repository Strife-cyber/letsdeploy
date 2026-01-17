use std::collections::HashMap;
use std::path::Path;

/// Enhanced deployment configuration with file support
#[derive(Debug, Clone)]
pub struct EnhancedDockerConfig {
    pub image: Option<String>,
    pub dockerfile: Option<String>,
    pub build_context: Option<String>,
    pub stack_type: Option<String>,
    pub port: u16,
    pub entrypoint: Option<String>,           // Custom entrypoint command
    pub working_dir: Option<String>,          // Custom working directory
    pub environment_vars: HashMap<String, String>,
    pub env_files: Vec<String>,             // .env files to load
    pub volumes: Vec<String>,
    pub networks: Vec<String>,
    pub restart_policy: String,
    pub memory_limit: Option<String>,
    pub cpu_limit: Option<String>,
    pub health_check: Option<HealthCheck>,
    pub gitignore_patterns: Vec<String>,     // Patterns to exclude from deployment
}

/// Health check configuration
#[derive(Debug, Clone)]
pub struct HealthCheck {
    pub command: Vec<String>,
    pub interval: u64,        // seconds
    pub timeout: u64,        // seconds
    pub retries: u32,
    pub start_period: u64,    // seconds
}

impl Default for EnhancedDockerConfig {
    fn default() -> Self {
        Self {
            image: None,
            dockerfile: None,
            build_context: None,
            stack_type: None,
            port: 3000,
            entrypoint: None,
            working_dir: None,
            environment_vars: HashMap::new(),
            env_files: Vec::new(),
            volumes: Vec::new(),
            networks: vec!["traefik-net".to_string()],
            restart_policy: "unless-stopped".to_string(),
            memory_limit: None,
            cpu_limit: None,
            health_check: None,
            gitignore_patterns: vec![
                "node_modules".to_string(),
                ".git".to_string(),
                "target".to_string(),
                "dist".to_string(),
                "build".to_string(),
                "*.log".to_string(),
                ".env".to_string(),
                ".env.local".to_string(),
                ".env.production".to_string(),
            ],
        }
    }
}

/// Stack-specific configuration
pub struct StackConfig;

impl StackConfig {
    /// Get default entrypoint for a stack
    pub fn get_default_entrypoint(stack: &str) -> Option<String> {
        match stack {
            "laravel" => Some("php artisan serve --host=0.0.0.0 --port=3000".to_string()),
            "next-js" => Some("npm start".to_string()),
            "nuxt-js" => Some("npm start".to_string()),
            "react" => Some("npm start".to_string()),
            "vue" => Some("npm run serve".to_string()),
            "angular" => Some("npm start".to_string()),
            "svelte" => Some("npm start".to_string()),
            "express" => Some("npm start".to_string()),
            "nest-js" => Some("npm run start:prod".to_string()),
            "django" => Some("python manage.py runserver 0.0.0.0:8000".to_string()),
            "flask" => Some("python app.py".to_string()),
            "fast-api" => Some("uvicorn main:app --host 0.0.0.0 --port 8000".to_string()),
            "html-css-js" => None, // Static sites use nginx
            _ => None,
        }
    }

    /// Get default working directory for a stack
    pub fn get_default_working_dir(stack: &str) -> Option<String> {
        match stack {
            "laravel" => Some("/var/www/html".to_string()),
            "next-js" | "nuxt-js" | "react" | "vue" | "angular" | "svelte" | "express" | "nest-js" => Some("/app".to_string()),
            "django" | "flask" | "fast-api" => Some("/app".to_string()),
            "html-css-js" => Some("/usr/share/nginx/html".to_string()),
            _ => None,
        }
    }

    /// Get default port for a stack
    pub fn get_default_port(stack: &str) -> u16 {
        match stack {
            "laravel" => 8000,
            "next-js" => 3000,
            "nuxt-js" => 3000,
            "react" => 3000,
            "vue" => 8080,
            "angular" => 4200,
            "svelte" => 5173,
            "express" => 3000,
            "nest-js" => 3000,
            "django" => 8000,
            "flask" => 5000,
            "fast-api" => 8000,
            "html-css-js" => 80,
            _ => 3000,
        }
    }

    /// Get default health check for a stack
    pub fn get_default_health_check(stack: &str) -> Option<HealthCheck> {
        match stack {
            "laravel" => Some(HealthCheck {
                command: vec!["php".to_string(), "artisan".to_string(), "config:cache".to_string()],
                interval: 30,
                timeout: 10,
                retries: 3,
                start_period: 40,
            }),
            "next-js" | "nuxt-js" | "react" | "vue" | "angular" | "svelte" | "express" | "nest-js" => {
                Some(HealthCheck {
                    command: vec!["curl".to_string(), "-f".to_string(), "http://localhost:3000".to_string()],
                    interval: 30,
                    timeout: 10,
                    retries: 3,
                    start_period: 40,
                })
            }
            "django" | "flask" | "fast-api" => Some(HealthCheck {
                command: vec!["curl".to_string(), "-f".to_string(), "http://localhost:8000".to_string()],
                interval: 30,
                timeout: 10,
                retries: 3,
                start_period: 40,
            }),
            "html-css-js" => Some(HealthCheck {
                command: vec!["curl".to_string(), "-f".to_string(), "http://localhost".to_string()],
                interval: 30,
                timeout: 10,
                retries: 3,
                start_period: 40,
            }),
            _ => None,
        }
    }

    /// Get common environment files for a stack
    pub fn get_common_env_files(stack: &str) -> Vec<String> {
        match stack {
            "laravel" => vec![".env".to_string()],
            "next-js" | "nuxt-js" | "react" | "vue" | "angular" | "svelte" | "express" | "nest-js" => {
                vec![".env".to_string(), ".env.local".to_string(), ".env.production".to_string()]
            }
            "django" | "flask" | "fast-api" => vec![".env".to_string()],
            "html-css-js" => vec![],
            _ => vec![],
        }
    }
}

/// File deployment manager
pub struct FileDeployer;

impl FileDeployer {
    /// Parse .gitignore and return excluded patterns
    pub fn parse_gitignore(project_path: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        let gitignore_path = Path::new(project_path).join(".gitignore");
        let mut patterns = Vec::new();

        if gitignore_path.exists() {
            let content = std::fs::read_to_string(&gitignore_path)?;
            for line in content.lines() {
                let pattern = line.trim();
                if !pattern.is_empty() && !pattern.starts_with('#') {
                    patterns.push(pattern.to_string());
                }
            }
        }

        Ok(patterns)
    }

    /// Check if a file should be excluded based on gitignore patterns
    pub fn should_exclude(file_path: &str, patterns: &[String]) -> bool {
        let file_name = Path::new(file_path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("");

        for pattern in patterns {
            if Self::matches_pattern(file_name, pattern) {
                return true;
            }
        }
        false
    }

    /// Simple pattern matching (supports * and ? wildcards)
    fn matches_pattern(file_name: &str, pattern: &str) -> bool {
        if pattern.is_empty() {
            return false;
        }

        // Handle exact match
        if !pattern.contains('*') && !pattern.contains('?') {
            return file_name == pattern;
        }

        // Handle directory patterns
        if pattern.ends_with('/') {
            let dir_pattern = &pattern[..pattern.len()-1];
            if file_name == dir_pattern {
                return true;
            }
        }

        // Handle wildcards (simplified)
        if pattern.contains('*') {
            let parts: Vec<&str> = pattern.split('*').collect();
            if parts.len() == 2 {
                return file_name.starts_with(parts[0]) && file_name.ends_with(parts[1]);
            }
        }

        false
    }

    /// Deploy environment files to the correct locations
    pub fn deploy_env_files(
        project_path: &str,
        config: &EnhancedDockerConfig,
        logs: &mut Vec<String>
    ) -> Result<(), Box<dyn std::error::Error>> {
        for env_file in &config.env_files {
            let source_path = Path::new(project_path).join(env_file);
            
            if source_path.exists() {
                let content = std::fs::read_to_string(&source_path)?;
                
                // Create environment file in deployment
                let target_path = Path::new(project_path).join(format!("deployed_{}", env_file));
                std::fs::write(&target_path, content)?;
                
                logs.push(format!("📝 Deployed environment file: {}", env_file));
                
                // Add to volumes
                // This would be handled in the deployment logic
            } else {
                logs.push(format!("⚠️  Environment file not found: {}", env_file));
            }
        }
        
        Ok(())
    }

    /// Get list of files to deploy (excluding gitignore patterns)
    pub fn get_deployable_files(
        project_path: &str,
        patterns: &[String]
    ) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        let mut files = Vec::new();
        
        fn scan_directory(dir: &Path, patterns: &[String], files: &mut Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
            for entry in std::fs::read_dir(dir)? {
                let entry = entry?;
                let path = entry.path();
                let path_str = path.to_string_lossy();
                
                if Self::should_exclude(&path_str, patterns) {
                    continue;
                }
                
                if path.is_dir() {
                    scan_directory(&path, patterns, files)?;
                } else {
                    files.push(path_str.to_string());
                }
            }
            Ok(())
        }
        
        scan_directory(Path::new(project_path), patterns, &mut files)?;
        Ok(files)
    }
}

/// Configuration loader for .env files
pub struct EnvLoader;

impl EnvLoader {
    /// Load environment variables from .env file
    pub fn load_env_file(env_file_path: &str) -> Result<HashMap<String, String>, Box<dyn std::error::Error>> {
        let mut env_vars = HashMap::new();
        
        if Path::new(env_file_path).exists() {
            let content = std::fs::read_to_string(env_file_path)?;
            
            for line in content.lines() {
                let line = line.trim();
                if !line.is_empty() && !line.starts_with('#') {
                    if let Some((key, value)) = line.split_once('=') {
                        env_vars.insert(key.trim().to_string(), value.trim().to_string());
                    }
                }
            }
        }
        
        Ok(env_vars)
    }

    /// Merge environment variables with precedence
    pub fn merge_env_vars(
        file_vars: HashMap<String, String>,
        config_vars: HashMap<String, String>
    ) -> HashMap<String, String> {
        let mut merged = file_vars;
        
        // Config vars override file vars
        for (key, value) in config_vars {
            merged.insert(key, value);
        }
        
        merged
    }
}
