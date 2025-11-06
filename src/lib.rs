pub mod types;
pub mod errors;
pub mod constants;
pub mod operations;
pub mod security;

pub use types::*;
pub use errors::*;
pub use constants::*;
pub use operations::*;
pub use security::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fhe_handle_creation() {
        let handle = FheHandle::new(FheType::Uint32, 0);
        assert!(!handle.is_initialized);
        assert_eq!(handle.fhe_type, FheType::Uint32);
        assert_eq!(handle.chain_id, 0);
        assert_eq!(handle.version, HANDLE_VERSION);
    }

    #[test]
    fn test_fhe_handle_deterministic_generation() {
        let input1 = [1u8, 2u8, 3u8];
        let input2 = [4u8, 5u8, 6u8];
        let inputs = [&input1[..], &input2[..]];
        
        let handle1 = FheHandle::generate_deterministic(
            fhe_operations::FHE_ADD,
            &inputs,
            FheType::Uint32,
            0,
        );
        
        let handle2 = FheHandle::generate_deterministic(
            fhe_operations::FHE_ADD,
            &inputs,
            FheType::Uint32,
            0,
        );
        
        assert_eq!(handle1, handle2);
        assert!(handle1.is_initialized);
        assert!(handle1.is_valid());
    }

    #[test]
    fn test_fhe_handle_different_inputs() {
        let input1 = [1u8, 2u8, 3u8];
        let input2 = [4u8, 5u8, 6u8];
        let inputs1 = [&input1[..]];
        let inputs2 = [&input2[..]];
        
        let handle1 = FheHandle::generate_deterministic(
            fhe_operations::FHE_ADD,
            &inputs1,
            FheType::Uint32,
            0,
        );
        
        let handle2 = FheHandle::generate_deterministic(
            fhe_operations::FHE_ADD,
            &inputs2,
            FheType::Uint32,
            0,
        );
        
        assert_ne!(handle1, handle2);
    }

    #[test]
    fn test_encrypted_types() {
        let handle = FheHandle::new(FheType::Uint32, 0);
        let euint32 = EUint32::new(handle);
        
        assert!(!euint32.is_valid());
        assert_eq!(euint32.handle.fhe_type, FheType::Uint32);
    }

    #[test]
    fn test_fhe_type_properties() {
        assert_eq!(FheType::Uint32.size_bytes(), 4);
        assert_eq!(FheType::Uint64.size_bytes(), 8);
        assert_eq!(FheType::Bool.size_bytes(), 1);
        assert_eq!(FheType::Address.size_bytes(), 32);
        
        assert_eq!(FheType::Uint32.operation_code(), 0x04);
        assert_eq!(FheType::Uint64.operation_code(), 0x05);
        assert_eq!(FheType::Bool.operation_code(), 0x01);
        assert_eq!(FheType::Address.operation_code(), 0x08);
    }

    #[test]
    fn test_handle_validation() {
        let handle = FheHandle::generate_deterministic(
            fhe_operations::FHE_ADD,
            &[&[1u8, 2u8, 3u8]],
            FheType::Uint32,
            0,
        );
        
        assert!(handle.validate_handle_size().is_ok());
        assert!(handle.validate_fhe_type().is_ok());
        assert!(handle.validate_chain_id(0).is_ok());
        assert!(handle.validate_version().is_ok());
        
        assert!(handle.validate_all(0).is_ok());
        
        assert!(handle.validate_chain_id(1).is_err());
    }

    #[test]
    fn test_encrypted_type_validation() {
        let handle = FheHandle::generate_deterministic(
            fhe_operations::FHE_ADD,
            &[&[1u8, 2u8, 3u8]],
            FheType::Uint32,
            0,
        );
        
        let euint32 = EUint32::new(handle);
        
        assert!(euint32.is_valid());
        assert!(euint32.is_initialized());
        
        let uninitialized_handle = FheHandle::new(FheType::Uint32, 0);
        let uninitialized_euint32 = EUint32::new(uninitialized_handle);
        
        assert!(!uninitialized_euint32.is_valid());
        assert!(!uninitialized_euint32.is_initialized());
    }

    #[test]
    fn test_arithmetic_operations() {
        let handle1 = FheHandle::generate_deterministic(
            fhe_operations::FHE_ADD,
            &[&[1u8, 2u8, 3u8]],
            FheType::Uint32,
            0,
        );
        
        let handle2 = FheHandle::generate_deterministic(
            fhe_operations::FHE_ADD,
            &[&[4u8, 5u8, 6u8]],
            FheType::Uint32,
            0,
        );
        
        let result = add(handle1.clone(), handle2.clone()).unwrap();
        assert!(result.is_valid());
        assert_eq!(result.fhe_type, FheType::Uint32);
        
        let sub_result = sub(handle1, handle2).unwrap();
        assert!(sub_result.is_valid());
        assert_eq!(sub_result.fhe_type, FheType::Uint32);
    }

    #[test]
    fn test_logical_operations() {
        let handle1 = FheHandle::generate_deterministic(
            fhe_operations::FHE_ADD,
            &[&[1u8, 2u8, 3u8]],
            FheType::Bool,
            0,
        );
        
        let handle2 = FheHandle::generate_deterministic(
            fhe_operations::FHE_ADD,
            &[&[4u8, 5u8, 6u8]],
            FheType::Bool,
            0,
        );
        
        let result = and(handle1.clone(), handle2.clone()).unwrap();
        assert!(result.is_valid());
        assert_eq!(result.fhe_type, FheType::Bool);
        
        let or_result = or(handle1, handle2).unwrap();
        assert!(or_result.is_valid());
        assert_eq!(or_result.fhe_type, FheType::Bool);
    }

    #[test]
    fn test_comparison_operations() {
        let handle1 = FheHandle::generate_deterministic(
            fhe_operations::FHE_ADD,
            &[&[1u8, 2u8, 3u8]],
            FheType::Uint32,
            0,
        );
        
        let handle2 = FheHandle::generate_deterministic(
            fhe_operations::FHE_ADD,
            &[&[4u8, 5u8, 6u8]],
            FheType::Uint32,
            0,
        );
        
        let result = eq(handle1.clone(), handle2.clone()).unwrap();
        assert!(result.is_valid());
        assert_eq!(result.fhe_type, FheType::Bool);
        
        let lt_result = lt(handle1, handle2).unwrap();
        assert!(lt_result.is_valid());
        assert_eq!(lt_result.fhe_type, FheType::Bool);
    }

    #[test]
    fn test_symbolic_executor() {
        let executor = SymbolicExecutor::new(0);
        
        let handle1 = FheHandle::generate_deterministic(
            fhe_operations::FHE_ADD,
            &[&[1u8, 2u8, 3u8]],
            FheType::Uint32,
            0,
        );
        
        let handle2 = FheHandle::generate_deterministic(
            fhe_operations::FHE_ADD,
            &[&[4u8, 5u8, 6u8]],
            FheType::Uint32,
            0,
        );
        
        let result = executor.execute_binary_operation::<Add>(&handle1, &handle2).unwrap();
        assert!(result.is_valid());
        assert_eq!(result.fhe_type, FheType::Uint32);
    }

    #[test]
    fn test_security_handle_validation() {
        let auditor = SecurityAuditor::new();
        
        let valid_handle = FheHandle::generate_deterministic(
            fhe_operations::FHE_ADD,
            &[&[1u8, 2u8, 3u8]],
            FheType::Uint32,
            0,
        );
        
        let result = auditor.validate_handle_security(&valid_handle).unwrap();
        assert!(result.status);
        assert_eq!(result.severity, SecurityLevel::Low);
    }

    #[test]
    fn test_operation_validation() {
        let auditor = SecurityAuditor::new();
        
        let result = auditor.validate_operation_security("add", &[1u8, 2u8, 3u8]).unwrap();
        assert!(result.status);
        assert_eq!(result.severity, SecurityLevel::Low);
        
        let invalid_result = auditor.validate_operation_security("invalid_op", &[1u8, 2u8, 3u8]).unwrap();
        assert!(!invalid_result.status);
        assert_eq!(invalid_result.severity, SecurityLevel::Critical);
    }

    #[test]
    fn test_logging_bounded_capacity() {
        let mut logger = SecurityLogger::with_capacity(3);
        logger.log("info", "e1");
        logger.log("info", "e2");
        logger.log("info", "e3");
        logger.log("info", "e4");
        logger.log("info", "e5");
        assert!(logger.len() <= 3);
        assert!(!logger.is_empty());
    }

    #[test]
    fn test_compliance_helpers() {
        let checks = vec![
            make_check("nist", "req-1", true, "ok"),
            make_check("nist", "req-2", false, "fail"),
            make_check("iso", "req-3", true, "ok"),
        ];
        let sum = summarize(&checks);
        assert_eq!(sum.total, 3);
        assert_eq!(sum.passed, 2);
        assert_eq!(sum.failed, 1);
        assert!(!all_passed(&checks));
    }

    #[test]
    fn test_vulnerability_helper() {
        let v = make_vulnerability(
            "  vuln id  ",
            Severity::High,
            "desc",
            &["comp-1", "", "comp-2"],
            " fix ",
        );
        assert_eq!(v.severity, SecurityLevel::High);
        assert!(!v.vulnerability_id.is_empty());
        assert!(v.affected_components.len() >= 2);
    }
}
