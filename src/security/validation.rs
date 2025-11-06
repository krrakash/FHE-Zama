use crate::{FheHandle, FheType, FhsvmError, SecurityLevel, ValidationResult, ComplianceCheck, VulnerabilityReport};
use crate::security::SecurityAuditor;

impl SecurityAuditor {
    pub fn validate_handle_security(&self, handle: &FheHandle) -> Result<ValidationResult, FhsvmError> {
        let mut checks = Vec::new();
        
        checks.push(self.validate_handle_integrity(handle)?);
        checks.push(self.validate_handle_format(handle)?);
        checks.push(self.validate_handle_authorization(handle)?);
        
        let has_critical_failures = checks.iter().any(|c| !c.status && c.severity == SecurityLevel::Critical);
        let has_high_failures = checks.iter().any(|c| !c.status && c.severity == SecurityLevel::High);
        
        let overall_status = !has_critical_failures && !has_high_failures;
        let overall_severity = if has_critical_failures {
            SecurityLevel::Critical
        } else if has_high_failures {
            SecurityLevel::High
        } else {
            SecurityLevel::Low
        };
        
        Ok(ValidationResult {
            check_name: "Handle Security Validation".to_string(),
            status: overall_status,
            message: if overall_status {
                "All handle security checks passed".to_string()
            } else {
                format!("Handle security validation failed: {} critical, {} high severity issues", 
                    checks.iter().filter(|c| !c.status && c.severity == SecurityLevel::Critical).count(),
                    checks.iter().filter(|c| !c.status && c.severity == SecurityLevel::High).count())
            },
            severity: overall_severity,
        })
    }
    
    fn validate_handle_integrity(&self, handle: &FheHandle) -> Result<ValidationResult, FhsvmError> {
        let is_valid = handle.is_valid();
        let has_non_zero_data = handle.data != [0u8; 32];
        let has_correct_size = handle.data.len() == 32;
        
        let status = is_valid && has_non_zero_data && has_correct_size;
        
        Ok(ValidationResult {
            check_name: "Handle Integrity".to_string(),
            status,
            message: if status {
                "Handle integrity validation passed".to_string()
            } else {
                "Handle integrity validation failed: invalid data or format".to_string()
            },
            severity: SecurityLevel::Critical,
        })
    }
    
    fn validate_handle_format(&self, handle: &FheHandle) -> Result<ValidationResult, FhsvmError> {
        let has_valid_type = matches!(
            handle.fhe_type,
            FheType::Bool | FheType::Uint8 | FheType::Uint16 |
            FheType::Uint32 | FheType::Uint64 | FheType::Uint128 |
            FheType::Uint256 | FheType::Address
        );
        
        let has_valid_version = handle.version == 0;
        let has_valid_chain_id = handle.chain_id == 0;
        
        let status = has_valid_type && has_valid_version && has_valid_chain_id;
        
        Ok(ValidationResult {
            check_name: "Handle Format".to_string(),
            status,
            message: if status {
                "Handle format validation passed".to_string()
            } else {
                "Handle format validation failed: invalid type, version, or chain ID".to_string()
            },
            severity: SecurityLevel::High,
        })
    }
    
    fn validate_handle_authorization(&self, handle: &FheHandle) -> Result<ValidationResult, FhsvmError> {
        let is_initialized = handle.is_initialized();
        let has_valid_chain_context = handle.chain_id == 0;
        
        let status = is_initialized && has_valid_chain_context;
        
        Ok(ValidationResult {
            check_name: "Handle Authorization".to_string(),
            status,
            message: if status {
                "Handle authorization validation passed".to_string()
            } else {
                "Handle authorization validation failed: unauthorized access or invalid context".to_string()
            },
            severity: SecurityLevel::High,
        })
    }
    
    pub fn validate_operation_security(&self, operation_type: &str, operation_data: &[u8]) -> Result<ValidationResult, FhsvmError> {
        let mut checks = Vec::new();
        
        checks.push(self.validate_operation_type(operation_type)?);
        checks.push(self.validate_operation_data(operation_data)?);
        
        let has_critical_failures = checks.iter().any(|c| !c.status && c.severity == SecurityLevel::Critical);
        let has_high_failures = checks.iter().any(|c| !c.status && c.severity == SecurityLevel::High);
        
        let overall_status = !has_critical_failures && !has_high_failures;
        let overall_severity = if has_critical_failures {
            SecurityLevel::Critical
        } else if has_high_failures {
            SecurityLevel::High
        } else {
            SecurityLevel::Low
        };
        
        Ok(ValidationResult {
            check_name: "Operation Security Validation".to_string(),
            status: overall_status,
            message: if overall_status {
                "All operation security checks passed".to_string()
            } else {
                format!("Operation security validation failed: {} critical, {} high severity issues", 
                    checks.iter().filter(|c| !c.status && c.severity == SecurityLevel::Critical).count(),
                    checks.iter().filter(|c| !c.status && c.severity == SecurityLevel::High).count())
            },
            severity: overall_severity,
        })
    }
    
    fn validate_operation_type(&self, operation_type: &str) -> Result<ValidationResult, FhsvmError> {
        let valid_operations = [
            "add", "sub", "mul", "div", "rem", "neg", "min", "max",
            "and", "or", "xor", "not",
            "eq", "ne", "lt", "le", "gt", "ge",
            "shl", "shr", "rotl", "rotr"
        ];
        
        let is_valid = valid_operations.contains(&operation_type);
        
        Ok(ValidationResult {
            check_name: "Operation Type".to_string(),
            status: is_valid,
            message: if is_valid {
                "Operation type validation passed".to_string()
            } else {
                format!("Operation type validation failed: '{}' is not a valid FHE operation", operation_type)
            },
            severity: SecurityLevel::Critical,
        })
    }
    
    fn validate_operation_data(&self, operation_data: &[u8]) -> Result<ValidationResult, FhsvmError> {
        let has_valid_length = operation_data.len() <= 1024;
        let has_valid_content = !operation_data.is_empty();
        let has_no_null_bytes = !operation_data.contains(&0);
        
        let status = has_valid_length && has_valid_content && has_no_null_bytes;
        
        Ok(ValidationResult {
            check_name: "Operation Data".to_string(),
            status,
            message: if status {
                "Operation data validation passed".to_string()
            } else {
                "Operation data validation failed: invalid data format or content".to_string()
            },
            severity: SecurityLevel::High,
        })
    }
    
    pub fn check_handle_compliance(&self, _handle: &FheHandle) -> Result<Vec<ComplianceCheck>, FhsvmError> {
        Ok(Vec::new())
    }
    
    pub fn check_operation_compliance(&self, _operation_type: &str, _operation_data: &[u8]) -> Result<Vec<ComplianceCheck>, FhsvmError> {
        Ok(Vec::new())
    }
    
    pub fn scan_handle_vulnerabilities(&self, _handle: &FheHandle) -> Result<Vec<VulnerabilityReport>, FhsvmError> {
        Ok(Vec::new())
    }
    
    pub fn scan_operation_vulnerabilities(&self, _operation_type: &str, _operation_data: &[u8]) -> Result<Vec<VulnerabilityReport>, FhsvmError> {
        Ok(Vec::new())
    }
}
