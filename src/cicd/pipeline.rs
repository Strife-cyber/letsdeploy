use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};
use serde::{Deserialize, Serialize};

/// Pipeline configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineConfig {
    pub id: String,
    pub name: String,
    pub project_path: String,
    pub repository_url: String,
    pub branch: String,
    pub stages: Vec<PipelineStage>,
    pub environment: HashMap<String, String>,
    pub triggers: Vec<String>, // Trigger types
    pub auto_deploy: bool,
    pub rollback_on_failure: bool,
}

/// Pipeline stage definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineStage {
    pub name: String,
    pub stage_type: StageType,
    pub commands: Vec<String>,
    pub timeout_seconds: u64,
    pub retry_count: u32,
    pub continue_on_failure: bool,
}

/// Types of pipeline stages
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum StageType {
    Build,
    Test,
    SecurityScan,
    Deploy,
    HealthCheck,
    Cleanup,
}

/// Pipeline execution result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineResult {
    pub pipeline_id: String,
    pub execution_id: String,
    pub status: PipelineStatus,
    pub started_at: SystemTime,
    pub completed_at: Option<SystemTime>,
    pub stage_results: Vec<StageResult>,
    pub logs: Vec<String>,
    pub error_message: Option<String>,
}

/// Pipeline execution status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PipelineStatus {
    Pending,
    Running,
    Success,
    Failed,
    Cancelled,
    RollingBack,
}

/// Individual stage result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StageResult {
    pub stage_name: String,
    pub status: PipelineStatus,
    pub started_at: SystemTime,
    pub completed_at: Option<SystemTime>,
    pub duration: std::time::Duration,
    pub logs: Vec<String>,
    pub error_message: Option<String>,
}

/// Manages CI/CD pipelines
pub struct PipelineManager {
    pipelines: HashMap<String, PipelineConfig>,
    executions: HashMap<String, PipelineResult>,
}

impl PipelineManager {
    /// Create a new pipeline manager
    pub fn new() -> Self {
        Self {
            pipelines: HashMap::new(),
            executions: HashMap::new(),
        }
    }

    /// Create a new pipeline
    pub fn create_pipeline(&mut self, config: PipelineConfig) -> Result<String, Box<dyn std::error::Error>> {
        let pipeline_id = config.id.clone();
        
        // Validate pipeline configuration
        self.validate_pipeline_config(&config)?;
        
        // Store pipeline
        self.pipelines.insert(pipeline_id.clone(), config);
        
        println!("✅ Pipeline created: {}", pipeline_id);
        Ok(pipeline_id)
    }

    /// Execute a pipeline
    pub fn execute_pipeline(&mut self, pipeline_id: &str) -> Result<String, Box<dyn std::error::Error>> {
        let pipeline = self.pipelines.get(pipeline_id)
            .ok_or("Pipeline not found")?;

        let execution_id = format!("{}-{}", pipeline_id, 
            SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs());

        let mut result = PipelineResult {
            pipeline_id: pipeline_id.to_string(),
            execution_id: execution_id.clone(),
            status: PipelineStatus::Running,
            started_at: SystemTime::now(),
            completed_at: None,
            stage_results: Vec::new(),
            logs: Vec::new(),
            error_message: None,
        };

        println!("🚀 Starting pipeline execution: {}", execution_id);

        // Execute stages sequentially
        for stage in &pipeline.stages {
            let stage_result = self.execute_stage(stage, &pipeline.environment)?;
            
            if stage_result.status == PipelineStatus::Failed && !stage.continue_on_failure {
                result.status = PipelineStatus::Failed;
                result.error_message = stage_result.error_message.clone();
                break;
            }
            
            result.stage_results.push(stage_result);
        }

        // Set final status
        if result.status == PipelineStatus::Running {
            result.status = PipelineStatus::Success;
        }
        
        result.completed_at = Some(SystemTime::now());
        
        // Store execution result
        self.executions.insert(execution_id.clone(), result.clone());
        
        println!("✅ Pipeline execution completed: {} - {:?}", execution_id, result.status);
        Ok(execution_id)
    }

    /// Execute a single stage
    fn execute_stage(&self, stage: &PipelineStage, env_vars: &HashMap<String, String>) -> Result<StageResult, Box<dyn std::error::Error>> {
        let start_time = SystemTime::now();
        let mut logs = Vec::new();
        let mut status = PipelineStatus::Running;

        println!("🔄 Executing stage: {}", stage.name);
        logs.push(format!("Starting stage: {}", stage.name));

        // Execute commands for the stage
        for command in &stage.commands {
            match self.execute_command(command, env_vars) {
                Ok(output) => {
                    logs.push(format!("Command: {}", command));
                    logs.push(output);
                }
                Err(e) => {
                    status = PipelineStatus::Failed;
                    logs.push(format!("Command failed: {}", command));
                    logs.push(format!("Error: {}", e));
                    break;
                }
            }
        }

        let completed_at = Some(SystemTime::now());
        let duration = completed_at.unwrap().duration_since(start_time)?;

        if status == PipelineStatus::Running {
            status = PipelineStatus::Success;
        }

        Ok(StageResult {
            stage_name: stage.name.clone(),
            status,
            started_at: start_time,
            completed_at,
            duration,
            logs,
            error_message: None,
        })
    }

    /// Execute a shell command
    fn execute_command(&self, command: &str, env_vars: &HashMap<String, String>) -> Result<String, Box<dyn std::error::Error>> {
        use std::process::Command;

        let output = Command::new("sh")
            .arg("-c")
            .arg(command)
            .envs(env_vars)
            .output()?;

        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).to_string())
        } else {
            let error = String::from_utf8_lossy(&output.stderr);
            Err(format!("Command failed: {}", error).into())
        }
    }

    /// Get pipeline execution status
    pub fn get_execution_status(&self, execution_id: &str) -> Option<&PipelineResult> {
        self.executions.get(execution_id)
    }

    /// List all pipelines
    pub fn list_pipelines(&self) -> Vec<&PipelineConfig> {
        self.pipelines.values().collect()
    }

    /// List all executions for a pipeline
    pub fn list_executions(&self, pipeline_id: &str) -> Vec<&PipelineResult> {
        self.executions
            .values()
            .filter(|e| e.pipeline_id == pipeline_id)
            .collect()
    }

    /// Cancel a running pipeline
    pub fn cancel_pipeline(&mut self, execution_id: &str) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(result) = self.executions.get_mut(execution_id) {
            if matches!(result.status, PipelineStatus::Running) {
                result.status = PipelineStatus::Cancelled;
                result.completed_at = Some(SystemTime::now());
                println!("🛑 Pipeline cancelled: {}", execution_id);
                return Ok(());
            }
        }
        Err("Pipeline not found or not running".into())
    }

    /// Validate pipeline configuration
    fn validate_pipeline_config(&self, config: &PipelineConfig) -> Result<(), Box<dyn std::error::Error>> {
        if config.name.is_empty() {
            return Err("Pipeline name cannot be empty".into());
        }

        if config.stages.is_empty() {
            return Err("Pipeline must have at least one stage".into());
        }

        for stage in &config.stages {
            if stage.name.is_empty() {
                return Err("Stage name cannot be empty".into());
            }
            if stage.commands.is_empty() {
                return Err("Stage must have at least one command".into());
            }
        }

        Ok(())
    }

    /// Create default pipeline for a project
    pub fn create_default_pipeline(
        project_path: &str,
        repository_url: &str,
        branch: &str,
        stack_type: &str
    ) -> PipelineConfig {
        let pipeline_id = format!("pipeline-{}", 
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs());

        let stages = match stack_type {
            "laravel" => vec![
                PipelineStage {
                    name: "Build".to_string(),
                    stage_type: StageType::Build,
                    commands: vec![
                        "composer install --no-dev --optimize-autoloader".to_string(),
                        "php artisan config:cache".to_string(),
                        "php artisan route:cache".to_string(),
                    ],
                    timeout_seconds: 300,
                    retry_count: 2,
                    continue_on_failure: false,
                },
                PipelineStage {
                    name: "Test".to_string(),
                    stage_type: StageType::Test,
                    commands: vec![
                        "php artisan test".to_string(),
                    ],
                    timeout_seconds: 180,
                    retry_count: 1,
                    continue_on_failure: false,
                },
                PipelineStage {
                    name: "Deploy".to_string(),
                    stage_type: StageType::Deploy,
                    commands: vec![
                        "echo 'Deploying application...'".to_string(),
                    ],
                    timeout_seconds: 120,
                    retry_count: 1,
                    continue_on_failure: false,
                },
            ],
            "next-js" | "nuxt-js" | "react" | "vue" | "angular" | "svelte" => vec![
                PipelineStage {
                    name: "Build".to_string(),
                    stage_type: StageType::Build,
                    commands: vec![
                        "npm install".to_string(),
                        "npm run build".to_string(),
                    ],
                    timeout_seconds: 600,
                    retry_count: 2,
                    continue_on_failure: false,
                },
                PipelineStage {
                    name: "Test".to_string(),
                    stage_type: StageType::Test,
                    commands: vec![
                        "npm test".to_string(),
                    ],
                    timeout_seconds: 300,
                    retry_count: 1,
                    continue_on_failure: false,
                },
                PipelineStage {
                    name: "Deploy".to_string(),
                    stage_type: StageType::Deploy,
                    commands: vec![
                        "echo 'Deploying application...'".to_string(),
                    ],
                    timeout_seconds: 120,
                    retry_count: 1,
                    continue_on_failure: false,
                },
            ],
            "django" | "flask" | "fast-api" => vec![
                PipelineStage {
                    name: "Build".to_string(),
                    stage_type: StageType::Build,
                    commands: vec![
                        "pip install -r requirements.txt".to_string(),
                    ],
                    timeout_seconds: 300,
                    retry_count: 2,
                    continue_on_failure: false,
                },
                PipelineStage {
                    name: "Test".to_string(),
                    stage_type: StageType::Test,
                    commands: vec![
                        "python manage.py test".to_string(),
                    ],
                    timeout_seconds: 180,
                    retry_count: 1,
                    continue_on_failure: false,
                },
                PipelineStage {
                    name: "Deploy".to_string(),
                    stage_type: StageType::Deploy,
                    commands: vec![
                        "echo 'Deploying application...'".to_string(),
                    ],
                    timeout_seconds: 120,
                    retry_count: 1,
                    continue_on_failure: false,
                },
            ],
            _ => vec![
                PipelineStage {
                    name: "Deploy".to_string(),
                    stage_type: StageType::Deploy,
                    commands: vec![
                        "echo 'Deploying static site...'".to_string(),
                    ],
                    timeout_seconds: 60,
                    retry_count: 1,
                    continue_on_failure: false,
                },
            ],
        };

        PipelineConfig {
            id: pipeline_id,
            name: format!("{} Pipeline", stack_type),
            project_path: project_path.to_string(),
            repository_url: repository_url.to_string(),
            branch: branch.to_string(),
            stages,
            environment: HashMap::new(),
            triggers: vec!["git_push".to_string()],
            auto_deploy: true,
            rollback_on_failure: true,
        }
    }
}

impl Default for PipelineManager {
    fn default() -> Self {
        Self::new()
    }
}
