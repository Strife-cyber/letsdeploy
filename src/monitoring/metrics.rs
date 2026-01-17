use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};
use serde::{Deserialize, Serialize};

/// Types of metrics we can collect
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MetricType {
    CpuUsage,
    MemoryUsage,
    DiskUsage,
    NetworkIn,
    NetworkOut,
    ResponseTime,
    RequestCount,
    ErrorRate,
    Uptime,
}

/// Metric value with timestamp
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricValue {
    pub metric_type: MetricType,
    pub value: f64,
    pub unit: String,
    pub timestamp: SystemTime,
    pub labels: HashMap<String, String>,
}

/// Metrics collector for containers
pub struct MetricsCollector {
    container_metrics: HashMap<String, Vec<MetricValue>>,
    retention_hours: u64,
}

impl MetricsCollector {
    /// Create a new metrics collector
    pub fn new(retention_hours: u64) -> Self {
        Self {
            container_metrics: HashMap::new(),
            retention_hours,
        }
    }

    /// Collect metrics for a container
    pub fn collect_metrics(&mut self, container_id: &str) -> Result<Vec<MetricValue>, Box<dyn std::error::Error>> {
        let mut metrics = Vec::new();
        let now = SystemTime::now();

        // Collect CPU usage
        if let Ok(cpu_usage) = self.get_container_cpu_usage(container_id) {
            metrics.push(MetricValue {
                metric_type: MetricType::CpuUsage,
                value: cpu_usage,
                unit: "percent".to_string(),
                timestamp: now,
                labels: HashMap::from([
                    ("container_id".to_string(), container_id.to_string()),
                ]),
            });
        }

        // Collect memory usage
        if let Ok(memory_usage) = self.get_container_memory_usage(container_id) {
            metrics.push(MetricValue {
                metric_type: MetricType::MemoryUsage,
                value: memory_usage,
                unit: "percent".to_string(),
                timestamp: now,
                labels: HashMap::from([
                    ("container_id".to_string(), container_id.to_string()),
                ]),
            });
        }

        // Collect disk usage
        if let Ok(disk_usage) = self.get_container_disk_usage(container_id) {
            metrics.push(MetricValue {
                metric_type: MetricType::DiskUsage,
                value: disk_usage,
                unit: "percent".to_string(),
                timestamp: now,
                labels: HashMap::from([
                    ("container_id".to_string(), container_id.to_string()),
                ]),
            });
        }

        // Store metrics
        let container_metrics = self.container_metrics.entry(container_id.to_string()).or_insert_with(Vec::new);
        container_metrics.extend(metrics.clone());

        // Clean old metrics
        self.cleanup_old_metrics(container_id);

        Ok(metrics)
    }

    /// Get CPU usage for a container
    fn get_container_cpu_usage(&self, container_id: &str) -> Result<f64, Box<dyn std::error::Error>> {
        use std::process::Command;

        let output = Command::new("docker")
            .args(&["stats", "--no-stream", "--format", "{{.CPUPerc}}", container_id])
            .output()?;

        if output.status.success() {
            let cpu_str = String::from_utf8_lossy(&output.stdout).trim();
            let cpu_str = cpu_str.trim_end_matches('%');
            cpu_str.parse::<f64>().map_err(|e| e.into())
        } else {
            Err("Failed to get CPU usage".into())
        }
    }

    /// Get memory usage for a container
    fn get_container_memory_usage(&self, container_id: &str) -> Result<f64, Box<dyn std::error::Error>> {
        use std::process::Command;

        let output = Command::new("docker")
            .args(&["stats", "--no-stream", "--format", "{{.MemPerc}}", container_id])
            .output()?;

        if output.status.success() {
            let mem_str = String::from_utf8_lossy(&output.stdout).trim();
            let mem_str = mem_str.trim_end_matches('%');
            mem_str.parse::<f64>().map_err(|e| e.into())
        } else {
            Err("Failed to get memory usage".into())
        }
    }

    /// Get disk usage for a container
    fn get_container_disk_usage(&self, container_id: &str) -> Result<f64, Box<dyn std::error::Error>> {
        use std::process::Command;

        let output = Command::new("docker")
            .args(&["exec", container_id, "df", "-h", "/"])
            .output()?;

        if output.status.success() {
            let output_str = String::from_utf8_lossy(&output.stdout);
            for line in output_str.lines().skip(1) {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 5 {
                    let usage_str = parts[4].trim_end_matches('%');
                    return usage_str.parse::<f64>().map_err(|e| e.into());
                }
            }
        }

        Err("Failed to get disk usage".into())
    }

    /// Get metrics for a container within a time range
    pub fn get_metrics(&self, container_id: &str, metric_type: Option<MetricType>, from: SystemTime, to: SystemTime) -> Vec<&MetricValue> {
        if let Some(metrics) = self.container_metrics.get(container_id) {
            metrics
                .iter()
                .filter(|m| {
                    m.timestamp >= from && m.timestamp <= to &&
                    metric_type.as_ref().map_or(true, |t| std::mem::discriminant(&m.metric_type) == std::mem::discriminant(t))
                })
                .collect()
        } else {
            Vec::new()
        }
    }

    /// Get latest metrics for a container
    pub fn get_latest_metrics(&self, container_id: &str) -> Vec<&MetricValue> {
        if let Some(metrics) = self.container_metrics.get(container_id) {
            metrics.iter().rev().take(10).collect()
        } else {
            Vec::new()
        }
    }

    /// Clean up old metrics based on retention policy
    fn cleanup_old_metrics(&mut self, container_id: &str) {
        if let Some(metrics) = self.container_metrics.get_mut(container_id) {
            let cutoff = SystemTime::now() - std::time::Duration::from_secs(self.retention_hours * 3600);
            metrics.retain(|m| m.timestamp >= cutoff);
        }
    }

    /// Get aggregated metrics for a container
    pub fn get_aggregated_metrics(&self, container_id: &str, metric_type: MetricType, from: SystemTime, to: SystemTime) -> Option<AggregatedMetrics> {
        let metrics: Vec<&MetricValue> = self.get_metrics(container_id, Some(metric_type), from, to);
        
        if metrics.is_empty() {
            return None;
        }

        let values: Vec<f64> = metrics.iter().map(|m| m.value).collect();
        let min = values.iter().fold(f64::INFINITY, |a, &b| a.min(b));
        let max = values.iter().fold(f64::NEG_INFINITY, |a, &b| a.max(b));
        let avg = values.iter().sum::<f64>() / values.len() as f64;

        Some(AggregatedMetrics {
            metric_type,
            min,
            max,
            avg,
            count: values.len(),
            from,
            to,
        })
    }

    /// List all containers being monitored
    pub fn list_containers(&self) -> Vec<String> {
        self.container_metrics.keys().cloned().collect()
    }

    /// Remove container from monitoring
    pub fn remove_container(&mut self, container_id: &str) {
        self.container_metrics.remove(container_id);
    }
}

/// Aggregated metrics for a time period
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AggregatedMetrics {
    pub metric_type: MetricType,
    pub min: f64,
    pub max: f64,
    pub avg: f64,
    pub count: usize,
    pub from: SystemTime,
    pub to: SystemTime,
}

impl Default for MetricsCollector {
    fn default() -> Self {
        Self::new(24) // 24 hours retention by default
    }
}
