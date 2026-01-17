use std::collections::HashMap;
use std::time::SystemTime;
use serde::{Deserialize, Serialize};

/// Security vulnerability scanner
pub struct SecurityScanner {
    scan_results: HashMap<String, VulnerabilityScan>,
}

impl SecurityScanner {
    /// Create a new security scanner
    pub fn new() -> Self {
        Self {
            scan_results: HashMap::new(),
        }
    }

    /// Scan a Docker image for vulnerabilities
    pub fn scan_image(&mut self, image: &str) -> Result<VulnerabilityScan, Box<dyn std::error::Error>> {
        println!("🔍 Scanning image for vulnerabilities: {}", image);

        let mut scan = VulnerabilityScan {
            image: image.to_string(),
            scanned_at: SystemTime::now(),
            issues: Vec::new(),
            status: ScanStatus::Running,
        };

        // Use Docker Scout or Trivy for scanning (fallback to basic checks)
        match self.run_vulnerability_scan(image) {
            Ok(mut issues) => {
                scan.issues.append(&mut issues);
                scan.status = ScanStatus::Completed;
                println!("✅ Scan completed for {}", image);
            }
            Err(e) => {
                scan.status = ScanStatus::Failed;
                scan.error_message = Some(format!("Scan failed: {}", e));
                println!("❌ Scan failed for {}: {}", image, e);
            }
        }

        self.scan_results.insert(image.to_string(), scan.clone());
        Ok(scan)
    }

    /// Run vulnerability scan using available tools
    fn run_vulnerability_scan(&self, image: &str) -> Result<Vec<SecurityIssue>, Box<dyn std::error::Error>> {
        let mut issues = Vec::new();

        // Try Trivy first
        if let Ok(trivy_issues) = self.run_trivy_scan(image) {
            issues.extend(trivy_issues);
        } else if let Ok(docker_scout_issues) = self.run_docker_scout_scan(image) {
            issues.extend(docker_scout_issues);
        } else {
            // Fallback to basic security checks
            issues.extend(self.run_basic_security_checks(image)?);
        }

        Ok(issues)
    }

    /// Run Trivy vulnerability scanner
    fn run_trivy_scan(&self, image: &str) -> Result<Vec<SecurityIssue>, Box<dyn std::error::Error>> {
        use std::process::Command;

        let output = Command::new("trivy")
            .args(&["image", "--format", "json", image])
            .output()?;

        if output.status.success() {
            let json_output = String::from_utf8_lossy(&output.stdout);
            self.parse_trivy_output(&json_output)
        } else {
            Err("Trivy scan failed".into())
        }
    }

    /// Run Docker Scout vulnerability scanner
    fn run_docker_scout_scan(&self, image: &str) -> Result<Vec<SecurityIssue>, Box<dyn std::error::Error>> {
        use std::process::Command;

        let output = Command::new("docker")
            .args(&["scout", "cves", "--format", "json", image])
            .output()?;

        if output.status.success() {
            let json_output = String::from_utf8_lossy(&output.stdout);
            self.parse_docker_scout_output(&json_output)
        } else {
            Err("Docker Scout scan failed".into())
        }
    }

    /// Run basic security checks
    fn run_basic_security_checks(&self, image: &str) -> Result<Vec<SecurityIssue>, Box<dyn std::error::Error>> {
        use std::process::Command;

        let mut issues = Vec::new();

        // Check if image is running as root
        let output = Command::new("docker")
            .args(&["run", "--rm", image, "whoami"])
            .output()?;

        if output.status.success() {
            let user = String::from_utf8_lossy(&output.stdout).trim();
            if user == "root" {
                issues.push(SecurityIssue {
                    id: "ROOT_USER".to_string(),
                    title: "Container running as root user".to_string(),
                    description: "Container is configured to run as root user, which is a security risk".to_string(),
                    severity: SecuritySeverity::Medium,
                    package: None,
                    version: None,
                    cve_id: None,
                    fixed_version: None,
                });
            }
        }

        // Check for exposed ports
        let inspect_output = Command::new("docker")
            .args(&["inspect", image])
            .output()?;

        if inspect_output.status.success() {
            let json_output = String::from_utf8_lossy(&inspect_output.stdout);
            if let Ok(ports) = self.extract_exposed_ports(&json_output) {
                if ports.len() > 1 {
                    issues.push(SecurityIssue {
                        id: "MULTIPLE_PORTS".to_string(),
                        title: "Multiple exposed ports".to_string(),
                        description: format!("Container exposes {} ports, consider minimizing exposure", ports.len()),
                        severity: SecuritySeverity::Low,
                        package: None,
                        version: None,
                        cve_id: None,
                        fixed_version: None,
                    });
                }
            }
        }

        Ok(issues)
    }

    /// Parse Trivy JSON output
    fn parse_trivy_output(&self, json_output: &str) -> Result<Vec<SecurityIssue>, Box<dyn std::error::Error>> {
        let mut issues = Vec::new();
        
        // Parse Trivy JSON format (simplified)
        // In a real implementation, you'd parse the full JSON structure
        if json_output.contains("HIGH") || json_output.contains("CRITICAL") {
            issues.push(SecurityIssue {
                id: "TRIVY_HIGH".to_string(),
                title: "High severity vulnerabilities found".to_string(),
                description: "Trivy detected high or critical severity vulnerabilities".to_string(),
                severity: SecuritySeverity::High,
                package: Some("multiple".to_string()),
                version: None,
                cve_id: None,
                fixed_version: None,
            });
        }

        Ok(issues)
    }

    /// Parse Docker Scout JSON output
    fn parse_docker_scout_output(&self, json_output: &str) -> Result<Vec<SecurityIssue>, Box<dyn std::error::Error>> {
        let mut issues = Vec::new();
        
        // Parse Docker Scout JSON format (simplified)
        if json_output.contains("vulnerabilities") {
            issues.push(SecurityIssue {
                id: "DOCKER_SCOUT".to_string(),
                title: "Vulnerabilities found by Docker Scout".to_string(),
                description: "Docker Scout detected vulnerabilities in the image".to_string(),
                severity: SecuritySeverity::Medium,
                package: Some("multiple".to_string()),
                version: None,
                cve_id: None,
                fixed_version: None,
            });
        }

        Ok(issues)
    }

    /// Extract exposed ports from Docker inspect output
    fn extract_exposed_ports(&self, json_output: &str) -> Result<Vec<u16>, Box<dyn std::error::Error>> {
        let mut ports = Vec::new();
        
        // Simple regex to extract ports (in a real implementation, use proper JSON parsing)
        for line in json_output.lines() {
            if line.contains("\"ExposedPorts\"") {
                // Extract port numbers from the JSON
                let re = regex::Regex::new(r"\"(\d+)/tcp\"")?;
                for cap in re.captures_iter(line) {
                    if let Some(port_str) = cap.get(1) {
                        if let Ok(port) = port_str.as_str().parse::<u16>() {
                            ports.push(port);
                        }
                    }
                }
            }
        }

        Ok(ports)
    }

    /// Get scan results for an image
    pub fn get_scan_results(&self, image: &str) -> Option<&VulnerabilityScan> {
        self.scan_results.get(image)
    }

    /// List all scanned images
    pub fn list_scanned_images(&self) -> Vec<String> {
        self.scan_results.keys().cloned().collect()
    }

    /// Check if image passes security policy
    pub fn passes_security_policy(&self, image: &str, policy: &SecurityPolicy) -> Result<bool, Box<dyn std::error::Error>> {
        let scan = self.get_scan_results(image)
            .ok_or("No scan results found for image")?;

        match scan.status {
            ScanStatus::Completed => {
                // Check against policy
                let high_count = scan.issues.iter()
                    .filter(|i| matches!(i.severity, SecuritySeverity::High | SecuritySeverity::Critical))
                    .count();

                let medium_count = scan.issues.iter()
                    .filter(|i| matches!(i.severity, SecuritySeverity::Medium))
                    .count();

                Ok(high_count <= policy.max_high_vulnerabilities && 
                   medium_count <= policy.max_medium_vulnerabilities)
            }
            ScanStatus::Failed => Err("Scan failed".into()),
            ScanStatus::Running => Err("Scan still running".into()),
        }
    }
}

/// Vulnerability scan result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VulnerabilityScan {
    pub image: String,
    pub scanned_at: SystemTime,
    pub issues: Vec<SecurityIssue>,
    pub status: ScanStatus,
    pub error_message: Option<String>,
}

/// Scan status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ScanStatus {
    Running,
    Completed,
    Failed,
}

/// Security issue/vulnerability
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityIssue {
    pub id: String,
    pub title: String,
    pub description: String,
    pub severity: SecuritySeverity,
    pub package: Option<String>,
    pub version: Option<String>,
    pub cve_id: Option<String>,
    pub fixed_version: Option<String>,
}

/// Security severity levels
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SecuritySeverity {
    Low,
    Medium,
    High,
    Critical,
}

/// Security policy for vulnerability acceptance
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityPolicy {
    pub name: String,
    pub max_high_vulnerabilities: usize,
    pub max_medium_vulnerabilities: usize,
    pub allow_critical: bool,
    pub require_scan: bool,
}

impl Default for SecurityScanner {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for SecurityPolicy {
    fn default() -> Self {
        Self {
            name: "Default Policy".to_string(),
            max_high_vulnerabilities: 0,
            max_medium_vulnerabilities: 5,
            allow_critical: false,
            require_scan: true,
        }
    }
}
