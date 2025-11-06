use crate::{FheHandle, FheType, FhsvmError, fhe_operations};
use crate::operations::FheOperation;

pub struct Add;
pub struct Sub;
pub struct Mul;
pub struct Div;
pub struct Rem;
pub struct Neg;
pub struct Min;
pub struct Max;

impl FheOperation for Add {
    type Input = (FheHandle, FheHandle);
    type Output = FheHandle;
    
    fn execute(input: Self::Input) -> Result<Self::Output, FhsvmError> {
        let (lhs, rhs) = input;
        if !lhs.is_compatible_with(&rhs) {
            return Err(FhsvmError::TypeMismatch);
        }
        Ok(FheHandle::generate_deterministic(
            fhe_operations::FHE_ADD,
            &[&lhs.data[..], &rhs.data[..]],
            lhs.fhe_type.clone(),
            0,
        ))
    }
    
    fn get_operation_code() -> u8 {
        fhe_operations::FHE_ADD
    }
    
    fn get_result_type() -> FheType {
        FheType::Uint32
    }
}

impl FheOperation for Sub {
    type Input = (FheHandle, FheHandle);
    type Output = FheHandle;
    
    fn execute(input: Self::Input) -> Result<Self::Output, FhsvmError> {
        let (lhs, rhs) = input;
        if !lhs.is_compatible_with(&rhs) {
            return Err(FhsvmError::TypeMismatch);
        }
        Ok(FheHandle::generate_deterministic(
            fhe_operations::FHE_SUB,
            &[&lhs.data[..], &rhs.data[..]],
            lhs.fhe_type.clone(),
            0,
        ))
    }
    
    fn get_operation_code() -> u8 {
        fhe_operations::FHE_SUB
    }
    
    fn get_result_type() -> FheType {
        FheType::Uint32
    }
}

impl FheOperation for Mul {
    type Input = (FheHandle, FheHandle);
    type Output = FheHandle;
    
    fn execute(input: Self::Input) -> Result<Self::Output, FhsvmError> {
        let (lhs, rhs) = input;
        if !lhs.is_compatible_with(&rhs) {
            return Err(FhsvmError::TypeMismatch);
        }
        Ok(FheHandle::generate_deterministic(
            fhe_operations::FHE_MUL,
            &[&lhs.data[..], &rhs.data[..]],
            lhs.fhe_type.clone(),
            0,
        ))
    }
    
    fn get_operation_code() -> u8 {
        fhe_operations::FHE_MUL
    }
    
    fn get_result_type() -> FheType {
        FheType::Uint32
    }
}

impl FheOperation for Div {
    type Input = (FheHandle, FheHandle);
    type Output = FheHandle;
    
    fn execute(input: Self::Input) -> Result<Self::Output, FhsvmError> {
        let (lhs, rhs) = input;
        if !lhs.is_compatible_with(&rhs) {
            return Err(FhsvmError::TypeMismatch);
        }
        Ok(FheHandle::generate_deterministic(
            fhe_operations::FHE_DIV,
            &[&lhs.data[..], &rhs.data[..]],
            lhs.fhe_type.clone(),
            0,
        ))
    }
    
    fn get_operation_code() -> u8 {
        fhe_operations::FHE_DIV
    }
    
    fn get_result_type() -> FheType {
        FheType::Uint32
    }
}

impl FheOperation for Rem {
    type Input = (FheHandle, FheHandle);
    type Output = FheHandle;
    
    fn execute(input: Self::Input) -> Result<Self::Output, FhsvmError> {
        let (lhs, rhs) = input;
        if !lhs.is_compatible_with(&rhs) {
            return Err(FhsvmError::TypeMismatch);
        }
        Ok(FheHandle::generate_deterministic(
            fhe_operations::FHE_REM,
            &[&lhs.data[..], &rhs.data[..]],
            lhs.fhe_type.clone(),
            0,
        ))
    }
    
    fn get_operation_code() -> u8 {
        fhe_operations::FHE_REM
    }
    
    fn get_result_type() -> FheType {
        FheType::Uint32
    }
}

impl FheOperation for Neg {
    type Input = FheHandle;
    type Output = FheHandle;
    
    fn execute(input: Self::Input) -> Result<Self::Output, FhsvmError> {
        Ok(FheHandle::generate_deterministic(
            fhe_operations::FHE_NEG,
            &[&input.data[..]],
            input.fhe_type.clone(),
            0,
        ))
    }
    
    fn get_operation_code() -> u8 {
        fhe_operations::FHE_NEG
    }
    
    fn get_result_type() -> FheType {
        FheType::Uint32
    }
}

impl FheOperation for Min {
    type Input = (FheHandle, FheHandle);
    type Output = FheHandle;
    
    fn execute(input: Self::Input) -> Result<Self::Output, FhsvmError> {
        let (lhs, rhs) = input;
        if !lhs.is_compatible_with(&rhs) {
            return Err(FhsvmError::TypeMismatch);
        }
        Ok(FheHandle::generate_deterministic(
            fhe_operations::FHE_MIN,
            &[&lhs.data[..], &rhs.data[..]],
            lhs.fhe_type.clone(),
            0,
        ))
    }
    
    fn get_operation_code() -> u8 {
        fhe_operations::FHE_MIN
    }
    
    fn get_result_type() -> FheType {
        FheType::Uint32
    }
}

impl FheOperation for Max {
    type Input = (FheHandle, FheHandle);
    type Output = FheHandle;
    
    fn execute(input: Self::Input) -> Result<Self::Output, FhsvmError> {
        let (lhs, rhs) = input;
        if !lhs.is_compatible_with(&rhs) {
            return Err(FhsvmError::TypeMismatch);
        }
        Ok(FheHandle::generate_deterministic(
            fhe_operations::FHE_MAX,
            &[&lhs.data[..], &rhs.data[..]],
            lhs.fhe_type.clone(),
            0,
        ))
    }
    
    fn get_operation_code() -> u8 {
        fhe_operations::FHE_MAX
    }
    
    fn get_result_type() -> FheType {
        FheType::Uint32
    }
}

pub fn add(lhs: FheHandle, rhs: FheHandle) -> Result<FheHandle, FhsvmError> {
    Add::execute((lhs, rhs))
}

pub fn sub(lhs: FheHandle, rhs: FheHandle) -> Result<FheHandle, FhsvmError> {
    Sub::execute((lhs, rhs))
}

pub fn mul(lhs: FheHandle, rhs: FheHandle) -> Result<FheHandle, FhsvmError> {
    Mul::execute((lhs, rhs))
}

pub fn div(lhs: FheHandle, rhs: FheHandle) -> Result<FheHandle, FhsvmError> {
    Div::execute((lhs, rhs))
}

pub fn rem(lhs: FheHandle, rhs: FheHandle) -> Result<FheHandle, FhsvmError> {
    Rem::execute((lhs, rhs))
}

pub fn neg(input: FheHandle) -> Result<FheHandle, FhsvmError> {
    Neg::execute(input)
}

pub fn min(lhs: FheHandle, rhs: FheHandle) -> Result<FheHandle, FhsvmError> {
    Min::execute((lhs, rhs))
}

pub fn max(lhs: FheHandle, rhs: FheHandle) -> Result<FheHandle, FhsvmError> {
    Max::execute((lhs, rhs))
}
