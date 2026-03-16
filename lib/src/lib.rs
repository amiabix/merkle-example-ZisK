use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MerkleProofInput {
    pub leaf: Vec<u8>,
    pub index: u32,
    pub siblings: Vec<[u8; 32]>,
    pub root: [u8; 32],
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MerkleResult {
    pub root: [u8; 32],
    pub leaf_index: u32,
    pub valid: bool,
}
