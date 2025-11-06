use crate::{FheHandle, FheType, FhsvmError, fhe_operations};
use crate::operations::FheOperation;

pub struct And;
pub struct Or;
pub struct Xor;
pub struct Not;

impl FheOperation for And {
    type Input = (FheHandle, FheHandle);
    type Output = FheHandle;
    
    fn execute(input: Self::Input) -> Result<Self::Output, FhsvmError> {
        let (lhs, rhs) = input;
        if !lhs.is_compatible_with(&rhs) {
            return Err(FhsvmError::TypeMismatch);
        }
        Ok(FheHandle::generate_deterministic(
            fhe_operations::FHE_BIT_AND,
            &[&lhs.data[..], &rhs.data[..]],
            lhs.fhe_type.clone(),
            0,
        ))
    }
    
    fn get_operation_code() -> u8 {
        fhe_operations::FHE_BIT_AND
    }
    
    fn get_result_type() -> FheType {
        FheType::Bool
    }
}

impl FheOperation for Or {
    type Input = (FheHandle, FheHandle);
    type Output = FheHandle;
    
    fn execute(input: Self::Input) -> Result<Self::Output, FhsvmError> {
        let (lhs, rhs) = input;
        if !lhs.is_compatible_with(&rhs) {
            return Err(FhsvmError::TypeMismatch);
        }
        Ok(FheHandle::generate_deterministic(
            fhe_operations::FHE_BIT_OR,
            &[&lhs.data[..], &rhs.data[..]],
            lhs.fhe_type.clone(),
            0,
        ))
    }
    
    fn get_operation_code() -> u8 {
        fhe_operations::FHE_BIT_OR
    }
    
    fn get_result_type() -> FheType {
        FheType::Bool
    }
}

impl FheOperation for Xor {
    type Input = (FheHandle, FheHandle);
    type Output = FheHandle;
    
    fn execute(input: Self::Input) -> Result<Self::Output, FhsvmError> {
        let (lhs, rhs) = input;
        if !lhs.is_compatible_with(&rhs) {
            return Err(FhsvmError::TypeMismatch);
        }
        Ok(FheHandle::generate_deterministic(
            fhe_operations::FHE_BIT_XOR,
            &[&lhs.data[..], &rhs.data[..]],
            lhs.fhe_type.clone(),
            0,
        ))
    }
    
    fn get_operation_code() -> u8 {
        fhe_operations::FHE_BIT_XOR
    }
    
    fn get_result_type() -> FheType {
        FheType::Bool
    }
}

impl FheOperation for Not {
    type Input = FheHandle;
    type Output = FheHandle;
    
    fn execute(input: Self::Input) -> Result<Self::Output, FhsvmError> {
        Ok(FheHandle::generate_deterministic(
            fhe_operations::FHE_NOT,
            &[&input.data[..]],
            input.fhe_type.clone(),
            0,
        ))
    }
    
    fn get_operation_code() -> u8 {
        fhe_operations::FHE_NOT
    }
    
    fn get_result_type() -> FheType {
        FheType::Bool
    }
}

pub fn and(lhs: FheHandle, rhs: FheHandle) -> Result<FheHandle, FhsvmError> {
    And::execute((lhs, rhs))
}

pub fn or(lhs: FheHandle, rhs: FheHandle) -> Result<FheHandle, FhsvmError> {
    Or::execute((lhs, rhs))
}

pub fn xor(lhs: FheHandle, rhs: FheHandle) -> Result<FheHandle, FhsvmError> {
    Xor::execute((lhs, rhs))
}

pub fn not(input: FheHandle) -> Result<FheHandle, FhsvmError> {
    Not::execute(input)
}
