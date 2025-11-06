use serde::{Deserialize, Serialize};
use std::hash::{Hash, Hasher};
use crate::{FhsvmError, HANDLE_VERSION, HANDLE_SIZE};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Hash)]
pub enum FheType {
    Bool,
    Uint8,
    Uint16,
    Uint32,
    Uint64,
    Uint128,
    Uint256,
    Address,
}

impl FheType {
    pub fn size_bytes(&self) -> usize {
        match self {
            FheType::Bool => 1,
            FheType::Uint8 => 1,
            FheType::Uint16 => 2,
            FheType::Uint32 => 4,
            FheType::Uint64 => 8,
            FheType::Uint128 => 16,
            FheType::Uint256 => 32,
            FheType::Address => 32,
        }
    }
    
    pub fn operation_code(&self) -> u8 {
        match self {
            FheType::Bool => 0x01,
            FheType::Uint8 => 0x02,
            FheType::Uint16 => 0x03,
            FheType::Uint32 => 0x04,
            FheType::Uint64 => 0x05,
            FheType::Uint128 => 0x06,
            FheType::Uint256 => 0x07,
            FheType::Address => 0x08,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FheHandle {
    pub data: [u8; 32],
    pub fhe_type: FheType,
    pub version: u8,
    pub chain_id: u64,
    pub is_initialized: bool,
}

impl FheHandle {
    pub fn new(fhe_type: FheType, chain_id: u64) -> Self {
        Self {
            data: [0u8; 32],
            fhe_type,
            version: HANDLE_VERSION,
            chain_id,
            is_initialized: false,
        }
    }
    
    pub fn generate_deterministic(
        operation: u8,
        inputs: &[&[u8]],
        fhe_type: FheType,
        chain_id: u64,
    ) -> Self {
        use sha2::{Digest, Sha256};
        
        let mut hasher = Sha256::new();
        hasher.update(&[operation]);
        hasher.update(&[fhe_type.operation_code()]);
        hasher.update(&chain_id.to_le_bytes());
        
        for input in inputs {
            hasher.update(input);
        }
        
        let hash = hasher.finalize();
        let mut data = [0u8; 32];
        data.copy_from_slice(&hash);
        
        Self {
            data,
            fhe_type,
            version: HANDLE_VERSION,
            chain_id,
            is_initialized: true,
        }
    }
    
    pub fn is_valid(&self) -> bool {
        self.is_initialized && 
        self.version == HANDLE_VERSION && 
        self.data != [0u8; 32]
    }
    
    pub fn is_initialized(&self) -> bool {
        self.data != [0u8; 32]
    }
    
    pub fn is_compatible_with(&self, other: &FheHandle) -> bool {
        self.fhe_type == other.fhe_type && 
        self.chain_id == other.chain_id &&
        self.version == other.version
    }
    
    pub fn validate_handle_size(&self) -> Result<(), FhsvmError> {
        if self.data.len() != HANDLE_SIZE {
            return Err(FhsvmError::InvalidHandle);
        }
        Ok(())
    }
    
    pub fn validate_fhe_type(&self) -> Result<(), FhsvmError> {
        match self.fhe_type {
            FheType::Bool | FheType::Uint8 | FheType::Uint16 | 
            FheType::Uint32 | FheType::Uint64 | FheType::Uint128 | 
            FheType::Uint256 | FheType::Address => Ok(()),
        }
    }
    
    pub fn validate_chain_id(&self, expected_chain_id: u64) -> Result<(), FhsvmError> {
        if self.chain_id != expected_chain_id {
            return Err(FhsvmError::ChainIdMismatch);
        }
        Ok(())
    }
    
    pub fn validate_version(&self) -> Result<(), FhsvmError> {
        if self.version != HANDLE_VERSION {
            return Err(FhsvmError::InvalidHandle);
        }
        Ok(())
    }
    
    pub fn validate_all(&self, expected_chain_id: u64) -> Result<(), FhsvmError> {
        self.validate_handle_size()?;
        self.validate_fhe_type()?;
        self.validate_chain_id(expected_chain_id)?;
        self.validate_version()?;
        Ok(())
    }
}

impl Hash for FheHandle {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.data.hash(state);
        self.fhe_type.hash(state);
        self.version.hash(state);
        self.chain_id.hash(state);
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EUint32 {
    pub handle: FheHandle,
}

impl EUint32 {
    pub fn new(handle: FheHandle) -> Self {
        assert_eq!(handle.fhe_type, FheType::Uint32);
        Self { handle }
    }
    
    pub fn is_valid(&self) -> bool {
        self.handle.is_valid()
    }
    
    pub fn is_initialized(&self) -> bool {
        self.handle.is_initialized()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EBool {
    pub handle: FheHandle,
}

impl EBool {
    pub fn new(handle: FheHandle) -> Self {
        assert_eq!(handle.fhe_type, FheType::Bool);
        Self { handle }
    }
    
    pub fn is_valid(&self) -> bool {
        self.handle.is_valid()
    }
    
    pub fn is_initialized(&self) -> bool {
        self.handle.is_initialized()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EUint8 {
    pub handle: FheHandle,
}

impl EUint8 {
    pub fn new(handle: FheHandle) -> Self {
        assert_eq!(handle.fhe_type, FheType::Uint8);
        Self { handle }
    }
    
    pub fn is_valid(&self) -> bool {
        self.handle.is_valid()
    }
    
    pub fn is_initialized(&self) -> bool {
        self.handle.is_initialized()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EUint16 {
    pub handle: FheHandle,
}

impl EUint16 {
    pub fn new(handle: FheHandle) -> Self {
        assert_eq!(handle.fhe_type, FheType::Uint16);
        Self { handle }
    }
    
    pub fn is_valid(&self) -> bool {
        self.handle.is_valid()
    }
    
    pub fn is_initialized(&self) -> bool {
        self.handle.is_initialized()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EUint64 {
    pub handle: FheHandle,
}

impl EUint64 {
    pub fn new(handle: FheHandle) -> Self {
        assert_eq!(handle.fhe_type, FheType::Uint64);
        Self { handle }
    }
    
    pub fn is_valid(&self) -> bool {
        self.handle.is_valid()
    }
    
    pub fn is_initialized(&self) -> bool {
        self.handle.is_initialized()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EUint128 {
    pub handle: FheHandle,
}

impl EUint128 {
    pub fn new(handle: FheHandle) -> Self {
        assert_eq!(handle.fhe_type, FheType::Uint128);
        Self { handle }
    }
    
    pub fn is_valid(&self) -> bool {
        self.handle.is_valid()
    }
    
    pub fn is_initialized(&self) -> bool {
        self.handle.is_initialized()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EUint256 {
    pub handle: FheHandle,
}

impl EUint256 {
    pub fn new(handle: FheHandle) -> Self {
        assert_eq!(handle.fhe_type, FheType::Uint256);
        Self { handle }
    }
    
    pub fn is_valid(&self) -> bool {
        self.handle.is_valid()
    }
    
    pub fn is_initialized(&self) -> bool {
        self.handle.is_initialized()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EAddress {
    pub handle: FheHandle,
}

impl EAddress {
    pub fn new(handle: FheHandle) -> Self {
        assert_eq!(handle.fhe_type, FheType::Address);
        Self { handle }
    }
    
    pub fn is_valid(&self) -> bool {
        self.handle.is_valid()
    }
    
    pub fn is_initialized(&self) -> bool {
        self.handle.is_initialized()
    }
}