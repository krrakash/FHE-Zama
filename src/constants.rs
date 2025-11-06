pub const FHSVM_VERSION: u8 = 1;
pub const HANDLE_VERSION: u8 = 0;
pub const MAX_FHE_INPUTS: usize = 16;
pub const HANDLE_SIZE: usize = 32;

pub mod fhe_operations {
    pub const FHE_ADD: u8 = 0;
    pub const FHE_SUB: u8 = 1;
    pub const FHE_MUL: u8 = 2;
    pub const FHE_DIV: u8 = 3;
    pub const FHE_REM: u8 = 4;
    pub const FHE_BIT_AND: u8 = 5;
    pub const FHE_BIT_OR: u8 = 6;
    pub const FHE_BIT_XOR: u8 = 7;
    pub const FHE_SHL: u8 = 8;
    pub const FHE_SHR: u8 = 9;
    pub const FHE_ROTL: u8 = 10;
    pub const FHE_ROTR: u8 = 11;
    pub const FHE_EQ: u8 = 12;
    pub const FHE_NE: u8 = 13;
    pub const FHE_GE: u8 = 14;
    pub const FHE_GT: u8 = 15;
    pub const FHE_LE: u8 = 16;
    pub const FHE_LT: u8 = 17;
    pub const FHE_MIN: u8 = 18;
    pub const FHE_MAX: u8 = 19;
    pub const FHE_NEG: u8 = 20;
    pub const FHE_NOT: u8 = 21;
    pub const FHE_CAST: u8 = 23;
    pub const FHE_TRIVIAL_ENCRYPT: u8 = 24;
    pub const FHE_IF_THEN_ELSE: u8 = 25;
    pub const FHE_RAND: u8 = 26;
    pub const FHE_RAND_BOUNDED: u8 = 27;
    pub const FHE_GET_CIPHERTEXT: u8 = 32;
}