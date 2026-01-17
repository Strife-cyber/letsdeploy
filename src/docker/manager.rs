use crate::docker::{EnhancedDockerConfig, DeploymentResult, DockerImages, FileDeployer, EnvLoader, StackConfig};
use std::process::Command;
use std::path::Path;

/// Manages Docker container operations
pub struct DockerManager {
    docker_available: bool,
}

impl DockerManager {
    /// Create a new Docker manager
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

    /// Deploy a project using Docker with enhanced configuration
    pub fn deploy(&self, project_path: &str, mut config: EnhancedDockerConfig) -> Result<DeploymentResult, Box<dyn std::error::Error>> {
        let start_time = std::time::Instant::now();
        let mut logs = Vec::new();

        let container_name = self.generate_container_name(project_path);
        
        logs.push(format!("🐳 Starting enhanced deployment for: {}", project_path));
        logs.push(format!("📦 Container name: {}", container_name));

        // Stop and remove existing container if it exists
        self.cleanup_existing_container(&container_name, &mut logs)?;

        // Parse .gitignore and update patterns
        let gitignore_patterns = FileDeployer::parse_gitignore(project_path)?;
        config.gitignore_patterns.extend(gitignore_patterns);

        // Deploy environment files
        FileDeployer::deploy_env_files(project_path, &config, &mut logs)?;

        // Load environment variables from files
        let mut file_env_vars = HashMap::new();
        for env_file in &config.env_files {
            let env_path = Path::new(project_path).join(env_file);
            if env_path.exists() {
                let env_vars = EnvLoader::load_env_file(&env_path.to_string_lossy())?;
                file_env_vars = EnvLoader::merge_env_vars(file_env_vars, std::mem::take(&mut file_env_vars));
            }
        }

        // Merge environment variables (config overrides files)
        config.environment_vars = EnvLoader::merge_env_vars(file_env_vars, std::mem::take(&mut config.environment_vars));

        // Determine image strategy
        let image = match &config.image {
            Some(img) => img.clone(),
            None => {
                // Use stack-based image or build from Dockerfile
                if let Some(dockerfile) = &config.dockerfile {
                    logs.push(format!("🔨 Building image from Dockerfile: {}", dockerfile));
                    self.build_image(project_path, dockerfile, &container_name, &mut logs)?
                } else if let Some(stack) = &config.stack_type {
                    match DockerImages::get_image_for_stack(stack) {
                        Some(img) => {
                            logs.push(format!("📦 Using predefined image for stack '{}': {}", stack, img));
                            img
                        }
                        None => {
                            return Err(format!("No predefined image for stack: {}", stack).into());
                        }
                    }
                } else {
                    return Err("No image or stack specified".into());
                }
            }
        };

        // Set stack-specific defaults if not provided
        if let Some(stack) = &config.stack_type {
            if config.entrypoint.is_none() {
                config.entrypoint = StackConfig::get_default_entrypoint(stack);
            }
            if config.working_dir.is_none() {
                config.working_dir = StackConfig::get_default_working_dir(stack);
            }
            if config.port == 3000 { // Default value, check if stack has specific port
                config.port = StackConfig::get_default_port(stack);
            }
            if config.health_check.is_none() {
                config.health_check = StackConfig::get_default_health_check(stack);
            }
        }

        // Pull image if needed
        if !config.image.is_some() && config.dockerfile.is_none() {
            logs.push(format!("📥 Pulling image: {}", image));
            self.pull_image(&image, &mut logs)?;
        }

        // Create and run container with enhanced configuration
        let container_id = self.create_and_run_container_enhanced(&container_name, &image, &config, &mut logs)?;

        // Wait for container to be ready
        std::thread::sleep(std::time::Duration::from_secs(3));

        // Get container IP for URL generation
        let public_url = format!("http://{}.localhost", container_name);

        logs.push(format!("🌐 Enhanced container deployed at: {}", public_url));

        Ok(DeploymentResult::success(
            container_id,
            container_name,
            public_url,
            start_time.elapsed(),
            logs,
        ))
    }

    /// Build Docker image from Dockerfile
    fn build_image(&self, project_path: &str, dockerfile: &str, tag: &str, logs: &mut Vec<String>) -> Result<String, Box<dyn std::error::Error>> {
        let build_context = Path::new(project_path).parent().unwrap_or_else(|| Path::new("."));
        let dockerfile_path = Path::new(project_path).join(dockerfile);

        if !dockerfile_path.exists() {
            return Err(format!("Dockerfile not found: {}", dockerfile_path.display()).into());
        }

        let output = Command::new("docker")
            .args(&[
                "build",
                "-f", dockerfile,
                "-t", tag,
                build_context.to_str().unwrap()
            ])
            .output()?;

        logs.push(String::from_utf8_lossy(&output.stdout).to_string());

        if !output.status.success() {
            let error = String::from_utf8_lossy(&output.stderr);
            logs.push(format!("❌ Build failed: {}", error));
            return Err(format!("Docker build failed: {}", error).into());
        }

        logs.push("✅ Image built successfully".to_string());
        Ok(tag.to_string())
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

    /// Create and run Docker container with enhanced configuration
    fn create_and_run_container_enhanced(&self, container_name: &str, image: &str, config: &EnhancedDockerConfig, logs: &mut Vec<String>) -> Result<String, Box<dyn std::error::Error>> {
        let mut docker_args = vec![
            "run".to_string(),
            "-d".to_string(), // detached
            "--name".to_string(),
            container_name.to_string(),
            format!("--restart={}", config.restart_policy),
        ];

        // Add working directory
        if let Some(working_dir) = &config.working_dir {
            docker_args.push("-w".to_string());
            docker_args.push(working_dir.clone());
        }

        // Add port mapping
        docker_args.push("-p".to_string());
        docker_args.push(format!("{}:{}", config.port, config.port));

        // Add environment variables
        for (key, value) in &config.environment_vars {
            docker_args.push("-e".to_string());
            docker_args.push(format!("{}={}", key, value));
        }

        // Add environment files
        for env_file in &config.env_files {
            let env_file_path = format!("{}/deployed_{}", 
                std::env::current_dir()?.join("test_docker/zenith").display(), 
                env_file);
            docker_args.push("--env-file".to_string());
            docker_args.push(env_file_path);
        }

        // Add volumes
        for volume in &config.volumes {
            docker_args.push("-v".to_string());
            docker_args.push(volume.clone());
        }

        // Add networks
        for network in &config.networks {
            docker_args.push("--network".to_string());
            docker_args.push(network.clone());
        }

        // Add resource limits
        if let Some(memory) = &config.memory_limit {
            docker_args.push("--memory".to_string());
            docker_args.push(memory.clone());
        }

        if let Some(cpu) = &config.cpu_limit {
            docker_args.push("--cpus".to_string());
            docker_args.push(cpu.clone());
        }

        // Add health check
        if let Some(health_check) = &config.health_check {
            docker_args.push("--health-cmd".to_string());
            docker_args.push(format!("\"{}\"", health_check.command.join(" ")));
            docker_args.push("--health-interval".to_string());
            docker_args.push(format!("{}", health_check.interval));
            docker_args.push("--health-timeout".to_string());
            docker_args.push(format!("{}", health_check.timeout));
            docker_args.push("--health-retries".to_string());
            docker_args.push(format!("{}", health_check.retries));
            docker_args.push("--health-start-period".to_string());
            docker_args.push(format!("{}", health_check.start_period));
        }

        // Add custom entrypoint
        if let Some(entrypoint) = &config.entrypoint {
            docker_args.push("--entrypoint".to_string());
            docker_args.push(format!("\"sh\", \"-c\", \"{}\"", entrypoint));
        }

        // Add Traefik labels
        let traefik_labels = self.generate_traefik_labels(container_name, config.port);
        for label in traefik_labels {
            docker_args.push("-l".to_string());
            docker_args.push(label);
        }

        // Add image
        docker_args.push(image.to_string());

        logs.push(format!("🚀 Running enhanced container: docker {}", docker_args.join(" ")));

        let output = Command::new("docker")
            .args(&docker_args)
            .output()?;

        logs.push(String::from_utf8_lossy(&output.stdout).to_string());

        if !output.status.success() {
            let error = String::from_utf8_lossy(&output.stderr);
            logs.push(format!("❌ Enhanced container creation failed: {}", error));
            return Err(format!("Container creation failed: {}", error).into());
        }

        // Get container ID
        let container_id = String::from_utf8_lossy(&output.stdout).trim();
        logs.push(format!("✅ Enhanced container created with ID: {}", container_id));

        Ok(container_id.to_string())
    }
        let mut docker_args = vec![
            "run".to_string(),
            "-d".to_string(), // detached
            "--name".to_string(),
            container_name.to_string(),
            format!("--restart={}", config.restart_policy),
        ];

        // Add port mapping
        docker_args.push("-p".to_string());
        docker_args.push(format!("{}:{}", config.port, config.port));

        // Add environment variables
        for (key, value) in &config.environment_vars {
            docker_args.push("-e".to_string());
            docker_args.push(format!("{}={}", key, value));
        }

        // Add volumes
        for volume in &config.volumes {
            docker_args.push("-v".to_string());
            docker_args.push(volume.clone());
        }

        // Add networks
        for network in &config.networks {
            docker_args.push("--network".to_string());
            docker_args.push(network.clone());
        }

        // Add resource limits
        if let Some(memory) = &config.memory_limit {
            docker_args.push("--memory".to_string());
            docker_args.push(memory.clone());
        }

        if let Some(cpu) = &config.cpu_limit {
            docker_args.push("--cpus".to_string());
            docker_args.push(cpu.clone());
        }

        // Add Traefik labels
        let traefik_labels = self.generate_traefik_labels(container_name, config.port);
        for label in traefik_labels {
            docker_args.push("-l".to_string());
            docker_args.push(label);
        }

        // Add image
        docker_args.push(image.to_string());

        logs.push(format!("🚀 Running container: docker {}", docker_args.join(" ")));

        let output = Command::new("docker")
            .args(&docker_args)
            .output()?;

        logs.push(String::from_utf8_lossy(&output.stdout).to_string());

        if !output.status.success() {
            let error = String::from_utf8_lossy(&output.stderr);
            logs.push(format!("❌ Container creation failed: {}", error));
            return Err(format!("Container creation failed: {}", error).into());
        }

        // Get container ID
        let container_id = String::from_utf8_lossy(&output.stdout).trim();
        logs.push(format!("✅ Container created with ID: {}", container_id));

        Ok(container_id.to_string())
    }

    /// Generate Traefik labels for a container
    fn generate_traefik_labels(&self, container_name: &str, port: u16) -> Vec<String> {
        vec![
            format!("traefik.enable=true"),
            format!("traefik.http.routers.{}-router.rule=Host(`{}.localhost`)", container_name),
            format!("traefik.http.routers.{}-router.entrypoints=web", container_name),
            format!("traefik.http.services.{}-service.loadbalancer.server.port={}", container_name, port),
        ]
    }

    /// Clean up existing container
    fn cleanup_existing_container(&self, container_name: &str, logs: &mut Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
        // Stop container if running
        let stop_output = Command::new("docker")
            .args(&["stop", container_name])
            .output();

        match stop_output {
            Ok(output) if output.status.success() => {
                logs.push(format!("🛑 Stopped existing container: {}", container_name));
            }
            Ok(_) => {
                logs.push(format!("ℹ️  No running container to stop: {}", container_name));
            }
            Err(_) => {
                logs.push(format!("ℹ️  No running container to stop: {}", container_name));
            }
        }

        // Remove container
        let rm_output = Command::new("docker")
            .args(&["rm", container_name])
            .output();

        match rm_output {
            Ok(output) if output.status.success() => {
                logs.push(format!("🗑️  Removed existing container: {}", container_name));
            }
            Ok(_) => {
                logs.push(format!("ℹ️  No container to remove: {}", container_name));
            }
            Err(_) => {
                logs.push(format!("ℹ️  No container to remove: {}", container_name));
            }
        }

        Ok(())
    }

    /// Generate unique container name
    fn generate_container_name(&self, project_path: &str) -> String {
        let path = Path::new(project_path);
        let project_name = path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("project");

        // Sanitize name for Docker
        let sanitized = project_name
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { '-' })
            .collect::<String>()
            .to_lowercase();

        // Add timestamp for uniqueness
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        format!("ld-{}-{}", sanitized, timestamp)
    }

    /// Stop and remove a deployed container
    pub fn undeploy(&self, container_name: &str) -> Result<(), Box<dyn std::error::Error>> {
        println!("🛑 Undeploying container: {}", container_name);

        // Stop container
        let stop_output = Command::new("docker")
            .args(&["stop", container_name])
            .output()?;

        if !stop_output.status.success() {
            let error = String::from_utf8_lossy(&stop_output.stderr);
            return Err(format!("Failed to stop container: {}", error).into());
        }

        // Remove container
        let rm_output = Command::new("docker")
            .args(&["rm", container_name])
            .output()?;

        if !rm_output.status.success() {
            let error = String::from_utf8_lossy(&rm_output.stderr);
            return Err(format!("Failed to remove container: {}", error).into());
        }

        println!("✅ Container undeployed successfully");
        Ok(())
    }

    /// List all LetsDeploy containers
    pub fn list_deployments(&self) -> Result<Vec<DeploymentInfo>, Box<dyn std::error::Error>> {
        let output = Command::new("docker")
            .args(&["ps", "--filter", "label=traefik.enable", "--format", "json"])
            .output()?;

        if !output.status.success() {
            return Err("Failed to list containers".into());
        }

        let json_output = String::from_utf8_lossy(&output.stdout);
        let containers: Vec<serde_json::Value> = serde_json::from_str(&json_output)?;

        let mut deployments = Vec::new();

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

                let ports = container_obj.get("Ports")
                    .and_then(|p| p.as_str())
                    .unwrap_or("")
                    .to_string();

                deployments.push(DeploymentInfo {
                    container_name: names,
                    container_id: id,
                    image,
                    status,
                    ports,
                });
            }
        }

        Ok(deployments)
    }
}

/// Information about a deployment
#[derive(Debug, Clone)]
pub struct DeploymentInfo {
    pub container_name: String,
    pub container_id: String,
    pub image: String,
    pub status: String,
    pub ports: String,
}
