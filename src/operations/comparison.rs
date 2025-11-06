use crate::{FheHandle, FheType, FhsvmError, fhe_operations};
use crate::operations::FheOperation;

pub struct Eq;
pub struct Ne;
pub struct Lt;
pub struct Le;
pub struct Gt;
pub struct Ge;

impl FheOperation for Eq {
    type Input = (FheHandle, FheHandle);
    type Output = FheHandle;
    
    fn execute(input: Self::Input) -> Result<Self::Output, FhsvmError> {
        let (lhs, rhs) = input;
        if !lhs.is_compatible_with(&rhs) {
            return Err(FhsvmError::TypeMismatch);
        }
        Ok(FheHandle::generate_deterministic(
            fhe_operations::FHE_EQ,
            &[&lhs.data[..], &rhs.data[..]],
            FheType::Bool,
            0,
        ))
    }
    
    fn get_operation_code() -> u8 {
        fhe_operations::FHE_EQ
    }
    
    fn get_result_type() -> FheType {
        FheType::Bool
    }
}

impl FheOperation for Ne {
    type Input = (FheHandle, FheHandle);
    type Output = FheHandle;
    
    fn execute(input: Self::Input) -> Result<Self::Output, FhsvmError> {
        let (lhs, rhs) = input;
        if !lhs.is_compatible_with(&rhs) {
            return Err(FhsvmError::TypeMismatch);
        }
        Ok(FheHandle::generate_deterministic(
            fhe_operations::FHE_NE,
            &[&lhs.data[..], &rhs.data[..]],
            FheType::Bool,
            0,
        ))
    }
    
    fn get_operation_code() -> u8 {
        fhe_operations::FHE_NE
    }
    
    fn get_result_type() -> FheType {
        FheType::Bool
    }
}

impl FheOperation for Lt {
    type Input = (FheHandle, FheHandle);
    type Output = FheHandle;
    
    fn execute(input: Self::Input) -> Result<Self::Output, FhsvmError> {
        let (lhs, rhs) = input;
        if !lhs.is_compatible_with(&rhs) {
            return Err(FhsvmError::TypeMismatch);
        }
        Ok(FheHandle::generate_deterministic(
            fhe_operations::FHE_LT,
            &[&lhs.data[..], &rhs.data[..]],
            FheType::Bool,
            0,
        ))
    }
    
    fn get_operation_code() -> u8 {
        fhe_operations::FHE_LT
    }
    
    fn get_result_type() -> FheType {
        FheType::Bool
    }
}

impl FheOperation for Le {
    type Input = (FheHandle, FheHandle);
    type Output = FheHandle;
    
    fn execute(input: Self::Input) -> Result<Self::Output, FhsvmError> {
        let (lhs, rhs) = input;
        if !lhs.is_compatible_with(&rhs) {
            return Err(FhsvmError::TypeMismatch);
        }
        Ok(FheHandle::generate_deterministic(
            fhe_operations::FHE_LE,
            &[&lhs.data[..], &rhs.data[..]],
            FheType::Bool,
            0,
        ))
    }
    
    fn get_operation_code() -> u8 {
        fhe_operations::FHE_LE
    }
    
    fn get_result_type() -> FheType {
        FheType::Bool
    }
}

impl FheOperation for Gt {
    type Input = (FheHandle, FheHandle);
    type Output = FheHandle;
    
    fn execute(input: Self::Input) -> Result<Self::Output, FhsvmError> {
        let (lhs, rhs) = input;
        if !lhs.is_compatible_with(&rhs) {
            return Err(FhsvmError::TypeMismatch);
        }
        Ok(FheHandle::generate_deterministic(
            fhe_operations::FHE_GT,
            &[&lhs.data[..], &rhs.data[..]],
            FheType::Bool,
            0,
        ))
    }
    
    fn get_operation_code() -> u8 {
        fhe_operations::FHE_GT
    }
    
    fn get_result_type() -> FheType {
        FheType::Bool
    }
}

impl FheOperation for Ge {
    type Input = (FheHandle, FheHandle);
    type Output = FheHandle;
    
    fn execute(input: Self::Input) -> Result<Self::Output, FhsvmError> {
        let (lhs, rhs) = input;
        if !lhs.is_compatible_with(&rhs) {
            return Err(FhsvmError::TypeMismatch);
        }
        Ok(FheHandle::generate_deterministic(
            fhe_operations::FHE_GE,
            &[&lhs.data[..], &rhs.data[..]],
            FheType::Bool,
            0,
        ))
    }
    
    fn get_operation_code() -> u8 {
        fhe_operations::FHE_GE
    }
    
    fn get_result_type() -> FheType {
        FheType::Bool
    }
}

pub fn eq(lhs: FheHandle, rhs: FheHandle) -> Result<FheHandle, FhsvmError> {
    Eq::execute((lhs, rhs))
}

pub fn ne(lhs: FheHandle, rhs: FheHandle) -> Result<FheHandle, FhsvmError> {
    Ne::execute((lhs, rhs))
}

pub fn lt(lhs: FheHandle, rhs: FheHandle) -> Result<FheHandle, FhsvmError> {
    Lt::execute((lhs, rhs))
}

pub fn le(lhs: FheHandle, rhs: FheHandle) -> Result<FheHandle, FhsvmError> {
    Le::execute((lhs, rhs))
}

pub fn gt(lhs: FheHandle, rhs: FheHandle) -> Result<FheHandle, FhsvmError> {
    Gt::execute((lhs, rhs))
}

pub fn ge(lhs: FheHandle, rhs: FheHandle) -> Result<FheHandle, FhsvmError> {
    Ge::execute((lhs, rhs))
}
