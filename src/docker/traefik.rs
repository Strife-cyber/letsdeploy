use std::process::Command;

/// Manages Traefik configuration and routing
pub struct TraefikManager;

impl TraefikManager {
    /// Check if Traefik is running
    pub fn is_traefik_running() -> Result<bool, Box<dyn std::error::Error>> {
        let output = Command::new("docker")
            .args(&["ps", "--filter", "name=traefik", "--format", "{{.Names}}"])
            .output()?;

        let result = String::from_utf8_lossy(&output.stdout);
        Ok(result.trim().contains("traefik"))
    }

    /// Get Traefik dashboard URL
    pub fn get_dashboard_url() -> Option<String> {
        Some("http://localhost:8080".to_string())
    }

    /// Create Traefik network if it doesn't exist
    pub fn ensure_traefik_network() -> Result<(), Box<dyn std::error::Error>> {
        let output = Command::new("docker")
            .args(&["network", "ls", "--filter", "name=traefik-net", "--format", "{{.Name}}"])
            .output()?;

        let result = String::from_utf8_lossy(&output.stdout);
        
        if !result.trim().contains("traefik-net") {
            println!("🌐 Creating Traefik network: traefik-net");
            
            let create_output = Command::new("docker")
                .args(&["network", "create", "traefik-net"])
                .output()?;

            if !create_output.status.success() {
                let error = String::from_utf8_lossy(&create_output.stderr);
                return Err(format!("Failed to create Traefik network: {}", error).into());
            }

            println!("✅ Traefik network created");
        } else {
            println!("ℹ️  Traefik network already exists");
        }

        Ok(())
    }

    /// Generate Traefik labels for a container
    pub fn generate_labels(container_name: &str, subdomain: &str, port: u16) -> Vec<String> {
        vec![
            // Enable Traefik for this container
            "traefik.enable=true".to_string(),
            
            // Router configuration
            format!("traefik.http.routers.{}-router.rule=Host(`{}`)", container_name, subdomain),
            format!("traefik.http.routers.{}-router.entrypoints=web,websecure", container_name),
            format!("traefik.http.routers.{}-router.tls.certresolver=letsencrypt", container_name),
            
            // Service configuration
            format!("traefik.http.services.{}-service.loadbalancer.server.port={}", container_name, port),
            
            // Middleware for HTTPS redirect
            format!("traefik.http.routers.{}-router.middlewares=https-redirect", container_name),
        ]
    }

    /// Generate HTTPS redirect middleware
    pub fn generate_https_redirect_middleware() -> Vec<String> {
        vec![
            "traefik.http.middlewares.https-redirect.redirectscheme.scheme=https".to_string(),
            "traefik.http.middlewares.https-redirect.redirectscheme.permanent=true".to_string(),
        ]
    }

    /// Setup Traefik with Let's Encrypt
    pub fn setup_traefik() -> Result<(), Box<dyn std::error::Error>> {
        println!("🚀 Setting up Traefik with Let's Encrypt...");

        // Ensure network exists
        Self::ensure_traefik_network()?;

        // Check if Traefik is already running
        if Self::is_traefik_running()? {
            println!("ℹ️  Traefik is already running");
            return Ok(());
        }

        // Create Traefik configuration directory
        std::fs::create_dir_all("./traefik")?;
        
        // Create acme.json for Let's Encrypt
        let acme_path = "./traefik/acme.json";
        if !std::path::Path::new(acme_path).exists() {
            std::fs::write(acme_path, "{}")?;
        }

        // Run Traefik container
        let output = Command::new("docker")
            .args(&[
                "run", "-d",
                "--name", "traefik",
                "--network", "traefik-net",
                "-p", "80:80",
                "-p", "443:443",
                "-p", "8080:8080",
                "-v", "/var/run/docker.sock:/var/run/docker.sock:ro",
                "-v", format!("{}/acme.json:/acme.json", std::env::current_dir()?.join("traefik").display()),
                "-l", "traefik.enable=false",
                "traefik:v2.10",
                "--api.insecure=true",
                "--providers.docker=true",
                "--providers.docker.exposedbydefault=false",
                "--entrypoints.web.address=:80",
                "--entrypoints.websecure.address=:443",
                "--certificatesresolvers.letsencrypt.acme.tlschallenge=true",
                "--certificatesresolvers.letsencrypt.acme.email=admin@letsdeploy.local",
                "--certificatesresolvers.letsencrypt.acme.storage=/acme.json",
                "--entrypoints.web.http.middlewares=https-redirect@docker",
            ])
            .output()?;

        if !output.status.success() {
            let error = String::from_utf8_lossy(&output.stderr);
            return Err(format!("Failed to start Traefik: {}", error).into());
        }

        println!("✅ Traefik started successfully");
        println!("🌐 Dashboard available at: http://localhost:8080");
        
        Ok(())
    }

    /// Get container URL from Traefik
    pub fn get_container_url(container_name: &str) -> Option<String> {
        Some(format!("http://{}.localhost", container_name))
    }

    /// Update container routing configuration
    pub fn update_routing(container_name: &str, subdomain: &str, port: u16) -> Result<(), Box<dyn std::error::Error>> {
        println!("🔄 Updating routing for container: {}", container_name);

        // Remove existing container
        let output = Command::new("docker")
            .args(&["stop", container_name])
            .output()?;

        // Start container with new labels
        let labels = Self::generate_labels(container_name, subdomain, port);
        let mut docker_args = vec![
            "start".to_string(),
            container_name.to_string(),
        ];

        for label in labels {
            docker_args.push("--label".to_string());
            docker_args.push(label);
        }

        let start_output = Command::new("docker")
            .args(&docker_args)
            .output()?;

        if !start_output.status.success() {
            let error = String::from_utf8_lossy(&start_output.stderr);
            return Err(format!("Failed to update routing: {}", error).into());
        }

        println!("✅ Routing updated for {}", container_name);
        Ok(())
    }

    /// Remove container from Traefik routing
    pub fn remove_routing(container_name: &str) -> Result<(), Box<dyn std::error::Error>> {
        println!("🗑️  Removing routing for container: {}", container_name);

        let output = Command::new("docker")
            .args(&["stop", container_name])
            .output()?;

        if !output.status.success() {
            let error = String::from_utf8_lossy(&output.stderr);
            return Err(format!("Failed to remove routing: {}", error).into());
        }

        println!("✅ Routing removed for {}", container_name);
        Ok(())
    }
}
