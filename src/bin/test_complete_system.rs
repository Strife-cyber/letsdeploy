use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};
use letsdeploy::docker::{DockerManager, EnhancedDockerConfig, DatabaseManager, DatabaseConfig, DatabaseType};
use letsdeploy::cicd::{PipelineManager, PipelineConfig};
use letsdeploy::monitoring::{MetricsCollector, MetricType};
use letsdeploy::security::{SecurityScanner, SecurityPolicy};
use letsdeploy::scaling::{AutoScaler, ScalingPolicy, TrafficMetrics};
use letsdeploy::backup::{BackupManager, BackupConfig, BackupType};
use letsdeploy::repo::{update_repo, SourceType};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🚀 Testing Complete LetsDeploy System...");
    println!("⏰ Timestamp: {:?}", SystemTime::now());
    
    // Test configuration
    let repo_url = "https://github.com/Strife-cyber/zenith.git";
    let project_path = "./test_complete/zenith";
    
    println!("\n📋 Test Configuration:");
    println!("  - Repository URL: {}", repo_url);
    println!("  - Project Path: {}", project_path);
    
    // Step 1: Clone repository
    println!("\n📥 Step 1: Cloning repository...");
    match update_repo(
        repo_url,
        project_path,
        SourceType::Git,
        Some("origin"),
        Some("main"),
        "remote"
    ) {
        Ok(_) => println!("  ✅ Repository cloned successfully"),
        Err(e) => {
            println!("  ❌ Clone failed: {}", e);
            return Err(e);
        }
    }
    
    // Step 2: Create CI/CD Pipeline
    println!("\n🔄 Step 2: Creating CI/CD Pipeline...");
    let mut pipeline_manager = PipelineManager::new();
    let pipeline_config = PipelineManager::create_default_pipeline(
        project_path,
        repo_url,
        "main",
        "html-css-js" // Static site
    );
    
    let pipeline_id = pipeline_manager.create_pipeline(pipeline_config)?;
    println!("  ✅ Pipeline created: {}", pipeline_id);
    
    // Execute pipeline
    let execution_id = pipeline_manager.execute_pipeline(&pipeline_id)?;
    println!("  🚀 Pipeline execution started: {}", execution_id);
    
    // Step 3: Security Scanning
    println!("\n🔍 Step 3: Security Scanning...");
    let mut security_scanner = SecurityScanner::new();
    
    // Scan a common image for vulnerabilities
    let scan_result = security_scanner.scan_image("nginx:alpine")?;
    println!("  ✅ Security scan completed");
    println!("    📊 Status: {:?}", scan_result.status);
    println!("    🐛 Issues found: {}", scan_result.issues.len());
    
    // Check against security policy
    let policy = SecurityPolicy::default();
    match security_scanner.passes_security_policy("nginx:alpine", &policy) {
        Ok(passes) => println!("  ✅ Security policy check: {}", if passes { "PASSED" } else { "FAILED" }),
        Err(e) => println!("  ⚠️  Security policy check failed: {}", e),
    }
    
    // Step 4: Database Creation
    println!("\n🗄️ Step 4: Creating Database...");
    let db_manager = DatabaseManager::new()?;
    
    let db_config = DatabaseConfig {
        db_type: DatabaseType::PostgreSQL,
        db_name: "complete_test_db".to_string(),
        db_user: "test_user".to_string(),
        db_password: "test_password_123".to_string(),
        container_name: Some("complete-test-db".to_string()),
        data_volume: Some("complete-test-db-data".to_string()),
        memory_limit: Some("256m".to_string()),
        cpu_limit: Some("0.25".to_string()),
    };
    
    let db_result = db_manager.create_database(db_config)?;
    println!("  ✅ Database created successfully");
    println!("    📦 Container: {}", db_result.container_name);
    println!("    🔌 Port: {}", db_result.port);
    println!("    🔗 Connection: {}", db_result.connection_string);
    
    // Step 5: Enhanced Docker Deployment
    println!("\n🐳 Step 5: Enhanced Docker Deployment...");
    let docker_manager = DockerManager::new()?;
    
    let mut docker_config = EnhancedDockerConfig {
        image: Some("nginx:alpine".to_string()),
        stack_type: Some("html-css-js".to_string()),
        port: 80,
        environment_vars: HashMap::from([
            ("NODE_ENV".to_string(), "production".to_string()),
            ("API_URL".to_string(), "http://complete-test-db.localhost:5432".to_string()),
        ]),
        env_files: vec![".env".to_string()],
        volumes: vec![
            format!("{}:/usr/share/nginx/html:ro", project_path),
        ],
        memory_limit: Some("128m".to_string()),
        cpu_limit: Some("0.1".to_string()),
        ..Default::default()
    };
    
    let deployment_result = docker_manager.deploy(project_path, docker_config)?;
    println!("  ✅ Application deployed successfully");
    println!("    📦 Container: {}", deployment_result.container_name);
    println!("    🌐 URL: {}", deployment_result.public_url);
    println!("    ⏱️  Duration: {:?}", deployment_result.duration);
    
    // Step 6: Monitoring Setup
    println!("\n📊 Step 6: Setting up Monitoring...");
    let mut metrics_collector = MetricsCollector::new(24); // 24 hours retention
    
    // Collect metrics for the deployed container
    let metrics = metrics_collector.collect_metrics(&deployment_result.container_id)?;
    println!("  ✅ Metrics collected");
    for metric in &metrics {
        println!("    📈 {:?}: {} {}", metric.metric_type, metric.value, metric.unit);
    }
    
    // Step 7: Auto-Scaling Configuration
    println!("\n📈 Step 7: Configuring Auto-Scaling...");
    let mut auto_scaler = AutoScaler::new();
    
    let scaling_policy = ScalingPolicy {
        min_replicas: 1,
        max_replicas: 5,
        scale_up_cpu_threshold: 70.0,
        scale_down_cpu_threshold: 20.0,
        ..Default::default()
    };
    
    auto_scaler.add_scaling_policy(&deployment_result.container_id, scaling_policy);
    println!("  ✅ Auto-scaling policy configured");
    
    // Simulate traffic metrics
    let traffic_metrics = TrafficMetrics {
        service_id: deployment_result.container_id.clone(),
        cpu_usage: 85.0, // High usage - should trigger scale up
        memory_usage: 60.0,
        requests_per_second: 150.0,
        average_response_time: 1200.0,
        error_rate: 0.01,
        timestamp: SystemTime::now(),
    };
    
    if let Some(scaling_decision) = auto_scaler.evaluate_scaling(&deployment_result.container_id, &traffic_metrics) {
        println!("  🔄 Scaling decision: {:?}", scaling_decision.action);
        println!("    👥 From {} to {} replicas", scaling_decision.current_replicas, scaling_decision.target_replicas);
        println!("    📝 Reason: {}", scaling_decision.reason);
    } else {
        println!("  ℹ️  No scaling needed");
    }
    
    // Step 8: Backup Configuration
    println!("\n💾 Step 8: Configuring Backups...");
    let mut backup_manager = BackupManager::new();
    
    // Configure database backup
    let db_backup_config = BackupConfig {
        backup_type: BackupType::Database,
        backup_location: "./backups".to_string(),
        auto_backup: true,
        backup_interval_seconds: 3600, // 1 hour for testing
        retention_count: 3,
        compression: true,
    };
    
    backup_manager.add_backup_config(&db_result.container_name, db_backup_config);
    
    // Create a backup
    let backup_record = backup_manager.create_backup(&db_result.container_name)?;
    println!("  ✅ Database backup created");
    println!("    📦 Backup ID: {}", backup_record.id);
    println!("    📊 Status: {:?}", backup_record.status);
    println!("    💾 Size: {} bytes", backup_record.size_bytes);
    
    // Step 9: System Status Summary
    println!("\n📋 Step 9: System Status Summary");
    println!("  🔄 CI/CD: Pipeline {} - {:?}", pipeline_id, 
        pipeline_manager.get_execution_status(&execution_id).map(|e| &e.status).unwrap_or(&letsdeploy::cicd::PipelineStatus::Failed));
    println!("  🔒 Security: {} vulnerabilities found", scan_result.issues.len());
    println!("  🗄️  Database: {} (Port: {})", db_result.container_name, db_result.port);
    println!("  🐳 Application: {} (Port: {})", deployment_result.container_name, 80);
    println!("  📊 Monitoring: {} metrics collected", metrics.len());
    println!("  📈 Scaling: {} replicas configured", 
        auto_scaler.get_current_replicas(&deployment_result.container_id).unwrap_or(0));
    println!("  💾 Backup: {} created", backup_record.id);
    
    // Step 10: Cleanup Instructions
    println!("\n🧹 Step 10: Cleanup Instructions");
    println!("  💡 To stop application: docker stop {}", deployment_result.container_name);
    println!("  💡 To remove application: docker rm {}", deployment_result.container_name);
    println!("  💡 To stop database: docker stop {}", db_result.container_name);
    println!("  💡 To remove database: docker rm {}", db_result.container_name);
    println!("  💡 To remove volume: docker volume rm complete-test-db-data");
    println!("  💡 To remove backups: rm -rf ./backups");
    
    println!("\n🎉 Complete System Test Finished Successfully!");
    println!("  🌐 Application URL: {}", deployment_result.public_url);
    println!("  🗄️  Database URL: {}", db_result.connection_string);
    println!("  📊 All systems operational! ✅");
    
    Ok(())
}
