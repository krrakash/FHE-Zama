use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FhsvmError {
    UninitializedHandle,
    InvalidFheType,
    HandleGenerationFailed,
    UnsupportedOperation,
    InvalidInput,
    TypeMismatch,
    InvalidHandle,
    ChainIdMismatch,
}

impl fmt::Display for FhsvmError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FhsvmError::UninitializedHandle => write!(f, "Handle is not initialized"),
            FhsvmError::InvalidFheType => write!(f, "Invalid FHE type"),
            FhsvmError::HandleGenerationFailed => write!(f, "Handle generation failed"),
            FhsvmError::UnsupportedOperation => write!(f, "Operation not supported for this type"),
            FhsvmError::InvalidInput => write!(f, "Invalid input parameters"),
            FhsvmError::TypeMismatch => write!(f, "Type mismatch in operation"),
            FhsvmError::InvalidHandle => write!(f, "Handle validation failed"),
            FhsvmError::ChainIdMismatch => write!(f, "Chain ID mismatch"),
        }
    }
}

impl std::error::Error for FhsvmError {}