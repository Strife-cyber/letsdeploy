use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};
use serde::{Deserialize, Serialize};

/// Auto-scaling manager for containers
pub struct AutoScaler {
    scaling_policies: HashMap<String, ScalingPolicy>,
    current_replicas: HashMap<String, u32>,
    scaling_history: Vec<ScalingEvent>,
}

impl AutoScaler {
    /// Create a new auto-scaler
    pub fn new() -> Self {
        Self {
            scaling_policies: HashMap::new(),
            current_replicas: HashMap::new(),
            scaling_history: Vec::new(),
        }
    }

    /// Add scaling policy for a service
    pub fn add_scaling_policy(&mut self, service_id: &str, policy: ScalingPolicy) {
        self.scaling_policies.insert(service_id.to_string(), policy);
        self.current_replicas.insert(service_id.to_string(), policy.min_replicas);
    }

    /// Evaluate scaling decisions based on metrics
    pub fn evaluate_scaling(&mut self, service_id: &str, metrics: &TrafficMetrics) -> Option<ScalingDecision> {
        let policy = self.scaling_policies.get(service_id)?;
        let current_replicas = *self.current_replicas.get(service_id).unwrap_or(&1);

        let decision = if self.should_scale_up(metrics, policy, current_replicas) {
            ScalingDecision {
                service_id: service_id.to_string(),
                action: ScalingAction::ScaleUp,
                current_replicas,
                target_replicas: (current_replicas + 1).min(policy.max_replicas),
                reason: "High CPU usage detected".to_string(),
                timestamp: SystemTime::now(),
            }
        } else if self.should_scale_down(metrics, policy, current_replicas) {
            ScalingDecision {
                service_id: service_id.to_string(),
                action: ScalingAction::ScaleDown,
                current_replicas,
                target_replicas: (current_replicas - 1).max(policy.min_replicas),
                reason: "Low CPU usage detected".to_string(),
                timestamp: SystemTime::now(),
            }
        } else {
            return None;
        };

        // Record scaling event
        self.record_scaling_event(&decision);

        Some(decision)
    }

    /// Check if service should scale up
    fn should_scale_up(&self, metrics: &TrafficMetrics, policy: &ScalingPolicy, current_replicas: u32) -> bool {
        if current_replicas >= policy.max_replicas {
            return false;
        }

        // Check CPU threshold
        if metrics.cpu_usage > policy.scale_up_cpu_threshold {
            return true;
        }

        // Check memory threshold
        if metrics.memory_usage > policy.scale_up_memory_threshold {
            return true;
        }

        // Check response time
        if metrics.average_response_time > policy.scale_up_response_time_threshold {
            return true;
        }

        // Check request rate
        if metrics.requests_per_second > policy.scale_up_requests_per_second_threshold {
            return true;
        }

        false
    }

    /// Check if service should scale down
    fn should_scale_down(&self, metrics: &TrafficMetrics, policy: &ScalingPolicy, current_replicas: u32) -> bool {
        if current_replicas <= policy.min_replicas {
            return false;
        }

        // Only scale down if all metrics are below thresholds for a sustained period
        let cpu_ok = metrics.cpu_usage < policy.scale_down_cpu_threshold;
        let memory_ok = metrics.memory_usage < policy.scale_down_memory_threshold;
        let response_ok = metrics.average_response_time < policy.scale_down_response_time_threshold;
        let requests_ok = metrics.requests_per_second < policy.scale_down_requests_per_second_threshold;

        cpu_ok && memory_ok && response_ok && requests_ok
    }

    /// Record a scaling event
    fn record_scaling_event(&mut self, decision: &ScalingDecision) {
        let event = ScalingEvent {
            id: format!("scale-{}", 
                SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()),
            service_id: decision.service_id.clone(),
            action: decision.action.clone(),
            from_replicas: decision.current_replicas,
            to_replicas: decision.target_replicas,
            reason: decision.reason.clone(),
            timestamp: decision.timestamp,
        };

        self.scaling_history.push(event);
        self.current_replicas.insert(decision.service_id.clone(), decision.target_replicas);
    }

    /// Get current replica count for a service
    pub fn get_current_replicas(&self, service_id: &str) -> Option<u32> {
        self.current_replicas.get(service_id).copied()
    }

    /// Get scaling history for a service
    pub fn get_scaling_history(&self, service_id: &str) -> Vec<&ScalingEvent> {
        self.scaling_history
            .iter()
            .filter(|e| e.service_id == service_id)
            .collect()
    }

    /// List all services with scaling policies
    pub fn list_services(&self) -> Vec<String> {
        self.scaling_policies.keys().cloned().collect()
    }

    /// Remove scaling policy for a service
    pub fn remove_scaling_policy(&mut self, service_id: &str) {
        self.scaling_policies.remove(service_id);
        self.current_replicas.remove(service_id);
    }
}

/// Scaling policy configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScalingPolicy {
    pub min_replicas: u32,
    pub max_replicas: u32,
    pub scale_up_cpu_threshold: f64,
    pub scale_down_cpu_threshold: f64,
    pub scale_up_memory_threshold: f64,
    pub scale_down_memory_threshold: f64,
    pub scale_up_response_time_threshold: f64,
    pub scale_down_response_time_threshold: f64,
    pub scale_up_requests_per_second_threshold: f64,
    pub scale_down_requests_per_second_threshold: f64,
    pub cooldown_period_seconds: u64,
}

/// Scaling decision
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScalingDecision {
    pub service_id: String,
    pub action: ScalingAction,
    pub current_replicas: u32,
    pub target_replicas: u32,
    pub reason: String,
    pub timestamp: SystemTime,
}

/// Scaling action
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ScalingAction {
    ScaleUp,
    ScaleDown,
}

/// Scaling event record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScalingEvent {
    pub id: String,
    pub service_id: String,
    pub action: ScalingAction,
    pub from_replicas: u32,
    pub to_replicas: u32,
    pub reason: String,
    pub timestamp: SystemTime,
}

/// Traffic metrics for scaling decisions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrafficMetrics {
    pub service_id: String,
    pub cpu_usage: f64,
    pub memory_usage: f64,
    pub requests_per_second: f64,
    pub average_response_time: f64,
    pub error_rate: f64,
    pub timestamp: SystemTime,
}

impl Default for ScalingPolicy {
    fn default() -> Self {
        Self {
            min_replicas: 1,
            max_replicas: 10,
            scale_up_cpu_threshold: 80.0,
            scale_down_cpu_threshold: 20.0,
            scale_up_memory_threshold: 80.0,
            scale_down_memory_threshold: 30.0,
            scale_up_response_time_threshold: 1000.0, // 1 second
            scale_down_response_time_threshold: 200.0, // 200ms
            scale_up_requests_per_second_threshold: 100.0,
            scale_down_requests_per_second_threshold: 10.0,
            cooldown_period_seconds: 300, // 5 minutes
        }
    }
}

impl Default for AutoScaler {
    fn default() -> Self {
        Self::new()
    }
}
