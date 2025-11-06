use crate::{FheHandle, FheType, FhsvmError};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

pub mod validation;
pub mod logging;
pub mod compliance;
pub mod vulnerability;

pub use validation::*;
pub use logging::*;
pub use compliance::*;
pub use vulnerability::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityAudit {
    pub audit_id: String,
    pub timestamp: u64,
    pub operation_type: String,
    pub security_level: SecurityLevel,
    pub validation_results: Vec<ValidationResult>,
    pub compliance_checks: Vec<ComplianceCheck>,
    pub vulnerabilities: Vec<VulnerabilityReport>,
    pub audit_status: AuditStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SecurityLevel {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AuditStatus {
    Passed,
    Failed,
    Warning,
    Pending,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationResult {
    pub check_name: String,
    pub status: bool,
    pub message: String,
    pub severity: SecurityLevel,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceCheck {
    pub standard: String,
    pub requirement: String,
    pub status: bool,
    pub details: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VulnerabilityReport {
    pub vulnerability_id: String,
    pub severity: SecurityLevel,
    pub description: String,
    pub affected_components: Vec<String>,
    pub remediation: String,
}

pub struct SecurityAuditor {
    audit_log: Vec<SecurityAudit>,
    security_policies: HashMap<String, SecurityPolicy>,
    compliance_standards: Vec<ComplianceStandard>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityPolicy {
    pub policy_id: String,
    pub name: String,
    pub description: String,
    pub rules: Vec<SecurityRule>,
    pub enforcement_level: SecurityLevel,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityRule {
    pub rule_id: String,
    pub condition: String,
    pub action: String,
    pub severity: SecurityLevel,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceStandard {
    pub standard_id: String,
    pub name: String,
    pub version: String,
    pub requirements: Vec<ComplianceRequirement>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceRequirement {
    pub req_id: String,
    pub description: String,
    pub mandatory: bool,
    pub verification_method: String,
}

impl SecurityAuditor {
    pub fn new() -> Self {
        Self {
            audit_log: Vec::new(),
            security_policies: HashMap::new(),
            compliance_standards: Vec::new(),
        }
    }
    
    pub fn audit_operation(
        &mut self,
        operation_type: &str,
        handles: &[FheHandle],
        operation_data: &[u8],
    ) -> Result<SecurityAudit, FhsvmError> {
        let audit_id = self.generate_audit_id();
        let timestamp = self.get_current_timestamp();
        
        let mut validation_results = Vec::new();
        let mut compliance_checks = Vec::new();
        let mut vulnerabilities = Vec::new();
        
        for handle in handles {
            let handle_validation = self.validate_handle_security(handle)?;
            validation_results.push(handle_validation);
            
            let handle_compliance = self.check_handle_compliance(handle)?;
            compliance_checks.extend(handle_compliance);
            
            let handle_vulnerabilities = self.scan_handle_vulnerabilities(handle)?;
            vulnerabilities.extend(handle_vulnerabilities);
        }
        
        let operation_validation = self.validate_operation_security(operation_type, operation_data)?;
        validation_results.push(operation_validation);
        
        let operation_compliance = self.check_operation_compliance(operation_type, operation_data)?;
        compliance_checks.extend(operation_compliance);
        
        let operation_vulnerabilities = self.scan_operation_vulnerabilities(operation_type, operation_data)?;
        vulnerabilities.extend(operation_vulnerabilities);
        
        let security_level = self.determine_security_level(&validation_results, &vulnerabilities);
        let audit_status = self.determine_audit_status(&validation_results, &compliance_checks, &vulnerabilities);
        
        let audit = SecurityAudit {
            audit_id,
            timestamp,
            operation_type: operation_type.to_string(),
            security_level,
            validation_results,
            compliance_checks,
            vulnerabilities,
            audit_status,
        };
        
        self.audit_log.push(audit.clone());
        Ok(audit)
    }
    
    fn generate_audit_id(&self) -> String {
        use sha2::{Sha256, Digest};
        let timestamp = self.get_current_timestamp();
        let mut hasher = Sha256::new();
        hasher.update(timestamp.to_le_bytes());
        hasher.update(b"fhsvm_security_audit");
        format!("audit_{:x}", hasher.finalize()[..8].iter().fold(0, |acc, &b| acc * 256 + b as u64))
    }
    
    fn get_current_timestamp(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs()
    }
    
    fn determine_security_level(
        &self,
        validation_results: &[ValidationResult],
        vulnerabilities: &[VulnerabilityReport],
    ) -> SecurityLevel {
        let has_critical_vulns = vulnerabilities.iter().any(|v| v.severity == SecurityLevel::Critical);
        let has_high_vulns = vulnerabilities.iter().any(|v| v.severity == SecurityLevel::High);
        let has_failed_validation = validation_results.iter().any(|v| !v.status && v.severity == SecurityLevel::Critical);
        
        if has_critical_vulns || has_failed_validation {
            SecurityLevel::Critical
        } else if has_high_vulns {
            SecurityLevel::High
        } else if validation_results.iter().any(|v| !v.status && v.severity == SecurityLevel::Medium) {
            SecurityLevel::Medium
        } else {
            SecurityLevel::Low
        }
    }
    
    fn determine_audit_status(
        &self,
        validation_results: &[ValidationResult],
        _compliance_checks: &[ComplianceCheck],
        vulnerabilities: &[VulnerabilityReport],
    ) -> AuditStatus {
        let has_critical_issues = validation_results.iter().any(|v| !v.status && v.severity == SecurityLevel::Critical)
            || vulnerabilities.iter().any(|v| v.severity == SecurityLevel::Critical);
        
        if has_critical_issues {
            AuditStatus::Failed
        } else if validation_results.iter().any(|v| !v.status) || vulnerabilities.iter().any(|v| v.severity == SecurityLevel::High) {
            AuditStatus::Warning
        } else {
            AuditStatus::Passed
        }
    }
    
    pub fn get_audit_log(&self) -> &[SecurityAudit] {
        &self.audit_log
    }
    
    pub fn get_security_summary(&self) -> SecuritySummary {
        let total_audits = self.audit_log.len();
        let passed_audits = self.audit_log.iter().filter(|a| a.audit_status == AuditStatus::Passed).count();
        let failed_audits = self.audit_log.iter().filter(|a| a.audit_status == AuditStatus::Failed).count();
        let warning_audits = self.audit_log.iter().filter(|a| a.audit_status == AuditStatus::Warning).count();
        
        let critical_vulnerabilities = self.audit_log.iter()
            .flat_map(|a| &a.vulnerabilities)
            .filter(|v| v.severity == SecurityLevel::Critical)
            .count();
        
        SecuritySummary {
            total_audits,
            passed_audits,
            failed_audits,
            warning_audits,
            critical_vulnerabilities,
            security_score: if total_audits > 0 {
                (passed_audits as f64 / total_audits as f64) * 100.0
            } else {
                100.0
            },
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecuritySummary {
    pub total_audits: usize,
    pub passed_audits: usize,
    pub failed_audits: usize,
    pub warning_audits: usize,
    pub critical_vulnerabilities: usize,
    pub security_score: f64,
}

impl Default for SecurityAuditor {
    fn default() -> Self {
        Self::new()
    }
}
