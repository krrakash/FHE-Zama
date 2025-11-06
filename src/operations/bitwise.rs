use crate::{FheHandle, FheType, FhsvmError, fhe_operations};
use crate::operations::FheOperation;

pub struct Shl;
pub struct Shr;
pub struct Rotl;
pub struct Rotr;

impl FheOperation for Shl {
    type Input = (FheHandle, FheHandle);
    type Output = FheHandle;
    
    fn execute(input: Self::Input) -> Result<Self::Output, FhsvmError> {
        let (lhs, rhs) = input;
        if !lhs.is_compatible_with(&rhs) {
            return Err(FhsvmError::TypeMismatch);
        }
        Ok(FheHandle::generate_deterministic(
            fhe_operations::FHE_SHL,
            &[&lhs.data[..], &rhs.data[..]],
            lhs.fhe_type.clone(),
            0,
        ))
    }
    
    fn get_operation_code() -> u8 {
        fhe_operations::FHE_SHL
    }
    
    fn get_result_type() -> FheType {
        FheType::Uint32
    }
}

impl FheOperation for Shr {
    type Input = (FheHandle, FheHandle);
    type Output = FheHandle;
    
    fn execute(input: Self::Input) -> Result<Self::Output, FhsvmError> {
        let (lhs, rhs) = input;
        if !lhs.is_compatible_with(&rhs) {
            return Err(FhsvmError::TypeMismatch);
        }
        Ok(FheHandle::generate_deterministic(
            fhe_operations::FHE_SHR,
            &[&lhs.data[..], &rhs.data[..]],
            lhs.fhe_type.clone(),
            0,
        ))
    }
    
    fn get_operation_code() -> u8 {
        fhe_operations::FHE_SHR
    }
    
    fn get_result_type() -> FheType {
        FheType::Uint32
    }
}

impl FheOperation for Rotl {
    type Input = (FheHandle, FheHandle);
    type Output = FheHandle;
    
    fn execute(input: Self::Input) -> Result<Self::Output, FhsvmError> {
        let (lhs, rhs) = input;
        if !lhs.is_compatible_with(&rhs) {
            return Err(FhsvmError::TypeMismatch);
        }
        Ok(FheHandle::generate_deterministic(
            fhe_operations::FHE_ROTL,
            &[&lhs.data[..], &rhs.data[..]],
            lhs.fhe_type.clone(),
            0,
        ))
    }
    
    fn get_operation_code() -> u8 {
        fhe_operations::FHE_ROTL
    }
    
    fn get_result_type() -> FheType {
        FheType::Uint32
    }
}

impl FheOperation for Rotr {
    type Input = (FheHandle, FheHandle);
    type Output = FheHandle;
    
    fn execute(input: Self::Input) -> Result<Self::Output, FhsvmError> {
        let (lhs, rhs) = input;
        if !lhs.is_compatible_with(&rhs) {
            return Err(FhsvmError::TypeMismatch);
        }
        Ok(FheHandle::generate_deterministic(
            fhe_operations::FHE_ROTR,
            &[&lhs.data[..], &rhs.data[..]],
            lhs.fhe_type.clone(),
            0,
        ))
    }
    
    fn get_operation_code() -> u8 {
        fhe_operations::FHE_ROTR
    }
    
    fn get_result_type() -> FheType {
        FheType::Uint32
    }
}

pub fn shl(lhs: FheHandle, rhs: FheHandle) -> Result<FheHandle, FhsvmError> {
    Shl::execute((lhs, rhs))
}

pub fn shr(lhs: FheHandle, rhs: FheHandle) -> Result<FheHandle, FhsvmError> {
    Shr::execute((lhs, rhs))
}

pub fn rotl(lhs: FheHandle, rhs: FheHandle) -> Result<FheHandle, FhsvmError> {
    Rotl::execute((lhs, rhs))
}

pub fn rotr(lhs: FheHandle, rhs: FheHandle) -> Result<FheHandle, FhsvmError> {
    Rotr::execute((lhs, rhs))
}
