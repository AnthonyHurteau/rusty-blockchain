use sha2::{Sha256, Digest};
use crate::models::block::Block;

pub fn hash_block_sha256(block: &Block) -> String {
    let block_data = serde_json::to_string(block).expect("Failed to serialize block");
    hash_sha256(&block_data)
}