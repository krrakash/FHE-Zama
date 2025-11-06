use crate::{FheHandle, FheType, FhsvmError, fhe_operations, HANDLE_VERSION};
use crate::types::*;

pub mod arithmetic;
pub mod logical;
pub mod comparison;
pub mod bitwise;

pub use arithmetic::*;
pub use logical::*;
pub use comparison::*;
pub use bitwise::*;

pub trait FheOperation {
    type Input;
    type Output;
    
    fn execute(input: Self::Input) -> Result<Self::Output, FhsvmError>;
    fn get_operation_code() -> u8;
    fn get_result_type() -> FheType;
}

pub struct SymbolicExecutor {
    chain_id: u64,
}

impl SymbolicExecutor {
    pub fn new(chain_id: u64) -> Self {
        Self { chain_id }
    }
    
    pub fn execute_binary_operation<T: FheOperation>(
        &self,
        lhs: &FheHandle,
        rhs: &FheHandle,
    ) -> Result<FheHandle, FhsvmError> {
        lhs.validate_all(self.chain_id)?;
        rhs.validate_all(self.chain_id)?;
        
        if !lhs.is_compatible_with(rhs) {
            return Err(FhsvmError::TypeMismatch);
        }
        
        let inputs = [&lhs.data[..], &rhs.data[..]];
        let result_handle = FheHandle::generate_deterministic(
            T::get_operation_code(),
            &inputs,
            T::get_result_type(),
            self.chain_id,
        );
        
        Ok(result_handle)
    }
    
    pub fn execute_unary_operation<T: FheOperation>(
        &self,
        input: &FheHandle,
    ) -> Result<FheHandle, FhsvmError> {
        input.validate_all(self.chain_id)?;
        
        let inputs = [&input.data[..]];
        let result_handle = FheHandle::generate_deterministic(
            T::get_operation_code(),
            &inputs,
            T::get_result_type(),
            self.chain_id,
        );
        
        Ok(result_handle)
    }
    
    pub fn execute_ternary_operation<T: FheOperation>(
        &self,
        condition: &FheHandle,
        true_value: &FheHandle,
        false_value: &FheHandle,
    ) -> Result<FheHandle, FhsvmError> {
        condition.validate_all(self.chain_id)?;
        true_value.validate_all(self.chain_id)?;
        false_value.validate_all(self.chain_id)?;
        
        if !true_value.is_compatible_with(false_value) {
            return Err(FhsvmError::TypeMismatch);
        }
        
        let inputs = [&condition.data[..], &true_value.data[..], &false_value.data[..]];
        let result_handle = FheHandle::generate_deterministic(
            T::get_operation_code(),
            &inputs,
            T::get_result_type(),
            self.chain_id,
        );
        
        Ok(result_handle)
    }
}
