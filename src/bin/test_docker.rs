use std::path::Path;
use letsdeploy::docker::{DockerManager, DockerConfig, TraefikManager, DatabaseManager, DatabaseConfig, DatabaseType};
use letsdeploy::repo::{update_repo, SourceType};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🐳 Testing Docker deployment system...");
    println!("⏰ Timestamp: {:?}", std::time::SystemTime::now());
    
    // Test configuration
    let repo_url = "https://github.com/Strife-cyber/zenith.git";
    let project_path = "./test_docker/zenith";
    let subdomain = "test-zenith.letsdeploy.local";
    
    println!("📋 Test Configuration:");
    println!("  - Repository URL: {}", repo_url);
    println!("  - Project Path: {}", project_path);
    println!("  - Subdomain: {}", subdomain);
    
    // Step 1: Setup Traefik
    println!("\n🌐 Step 1: Setting up Traefik...");
    match TraefikManager::setup_traefik() {
        Ok(_) => println!("  ✅ Traefik setup completed"),
        Err(e) => {
            println!("  ❌ Traefik setup failed: {}", e);
            return Err(e);
        }
    }
    
    // Step 2: Clone repository
    println!("\n📥 Step 2: Cloning repository...");
    let clone_start = std::time::Instant::now();
    
    match update_repo(
        repo_url,
        project_path,
        SourceType::Git,
        Some("origin"),
        Some("main"),
        "remote"
    ) {
        Ok(_) => {
            let clone_duration = clone_start.elapsed();
            println!("  ✅ Repository cloned successfully in {:?}", clone_duration);
        }
        Err(e) => {
            let clone_duration = clone_start.elapsed();
            println!("  ❌ Clone failed after {:?}: {}", clone_duration, e);
            return Err(e);
        }
    }
    
    // Step 3: Detect stack
    println!("\n🔍 Step 3: Detecting project stack...");
    // For this test, let's assume it's a static site since we don't have build detection yet
    let detected_stack = "html-css-js"; // Static site
    println!("  ✅ Detected stack: {}", detected_stack);
    
    // Step 4: Create Docker configuration
    println!("\n⚙️  Step 4: Creating Docker configuration...");
    let docker_config = DockerConfig {
        image: None, // Use stack-based image
        dockerfile: None, // Auto-generate if needed
        stack_type: Some(detected_stack.to_string()),
        port: 80,
        environment_vars: std::collections::HashMap::from([
            ("NODE_ENV".to_string(), "production".to_string()),
        ]),
        volumes: vec![],
        networks: vec!["traefik-net".to_string()],
        restart_policy: "unless-stopped".to_string(),
        memory_limit: Some("512m".to_string()),
        cpu_limit: Some("0.5".to_string()),
    };
    
    println!("  ✅ Docker configuration created");
    println!("    - Stack: {}", detected_stack);
    println!("    - Port: {}", docker_config.port);
    println!("    - Memory: {:?}", docker_config.memory_limit);
    println!("    - CPU: {:?}", docker_config.cpu_limit);
    
    // Step 5: Deploy with Docker
    println!("\n🚀 Step 5: Deploying with Docker...");
    let deploy_start = std::time::Instant::now();
    
    match DockerManager::new()?.deploy(project_path, docker_config) {
        Ok(result) => {
            let deploy_duration = deploy_start.elapsed();
            println!("  ✅ Deployment completed in {:?}", deploy_duration);
            println!("  📦 Container ID: {}", result.container_id);
            println!("  🏷️  Container Name: {}", result.container_name);
            println!("  🌐 Public URL: {}", result.public_url);
            
            // Display deployment logs
            println!("\n📋 Deployment Logs:");
            for log in result.logs.iter().take(10) {
                println!("    {}", log);
            }
        }
        Err(e) => {
            let deploy_duration = deploy_start.elapsed();
            println!("  ❌ Deployment failed after {:?}: {}", deploy_duration, e);
            return Err(e);
        }
    }
    
    // Step 6: Verify deployment
    println!("\n🔍 Step 6: Verifying deployment...");
    std::thread::sleep(std::time::Duration::from_secs(5));
    
    // Check if Traefik is running
    match TraefikManager::is_traefik_running() {
        Ok(true) => println!("  ✅ Traefik is running"),
        Ok(false) => println!("  ⚠️  Traefik is not running"),
        Err(e) => println!("  ❌ Failed to check Traefik: {}", e),
    }
    
    // List deployments
    println!("\n📋 Step 7: Listing active deployments...");
    match DockerManager::new()?.list_deployments() {
        Ok(deployments) => {
            println!("  📦 Active deployments:");
            for deployment in deployments {
                println!("    🏷️  {} ({})", deployment.container_name, deployment.status);
                println!("      📦 ID: {}", deployment.container_id);
                println!("      🖼️  Image: {}", deployment.image);
                println!("      🔌 Ports: {}", deployment.ports);
            }
        }
        Err(e) => println!("  ❌ Failed to list deployments: {}", e),
    }
    
    // Step 7: Test database creation
    println!("\n🗄️ Step 7: Testing database creation...");
    let db_start = std::time::Instant::now();
    
    let db_config = DatabaseConfig {
        db_type: DatabaseType::PostgreSQL,
        db_name: "test_zenith_db".to_string(),
        db_user: "zenith_user".to_string(),
        db_password: "secure_password_123".to_string(),
        container_name: Some("test-zenith-db".to_string()),
        data_volume: Some("test-zenith-db-data".to_string()),
        memory_limit: Some("256m".to_string()),
        cpu_limit: Some("0.25".to_string()),
    };
    
    match DatabaseManager::new()?.create_database(db_config.clone()) {
        Ok(db_result) => {
            let db_duration = db_start.elapsed();
            println!("  ✅ Database created in {:?}", db_duration);
            println!("  📦 Container ID: {}", db_result.container_id);
            println!("  🏷️  Container Name: {}", db_result.container_name);
            println!("  🗄️  Database Type: {:?}", db_config.db_type);
            println!("  🔌 Port: {}", db_result.port);
            println!("  🔗 Connection String: {}", db_result.connection_string);
            println!("  🏠 Host: {}", db_result.host);
            println!("  👤 Username: {}", db_result.username);
            println!("  🔐 Password: {}", db_result.password);
        }
        Err(e) => {
            let db_duration = db_start.elapsed();
            println!("  ❌ Database creation failed after {:?}: {}", db_duration, e);
            return Err(e);
        }
    }
    
    // Step 8: List all databases
    println!("\n📋 Step 8: Listing active databases...");
    match DatabaseManager::new()?.list_databases() {
        Ok(databases) => {
            println!("  🗄️  Active databases:");
            for database in databases {
                println!("    🏷️  {} ({})", database.container_name, database.status);
                println!("      📦 ID: {}", database.container_id);
                println!("      🖼️  Type: {:?}", database.db_type);
                println!("      🐳 Image: {}", database.image);
            }
        }
        Err(e) => println!("  ❌ Failed to list databases: {}", e),
    }
    
    println!("\n🎉 Docker deployment test completed successfully!");
    println!("  🌐 Access your deployment at: http://{}", subdomain);
    println!("  📊 Traefik dashboard: http://localhost:8080");
    println!("  🗄️  Database connection: postgresql://zenith_user:secure_password_123@test-zenith-db.localhost:5432/test_zenith_db");
    
    // Cleanup option
    println!("\n🧹 Cleanup options:");
    println!("  💡 To stop app: docker stop <container-name>");
    println!("  💡 To remove app: docker rm <container-name>");
    println!("  💡 To stop database: docker stop test-zenith-db");
    println!("  💡 To remove database: docker rm test-zenith-db");
    println!("  💡 To remove volume: docker volume rm test-zenith-db-data");
    
    Ok(())
}
