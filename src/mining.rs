use rayon::prelude::*;
use parking_lot::RwLock;
use std::sync::Arc;
use crate::block::Block;

pub struct Miner {
    difficulty: u32,
}

impl Miner {
    pub fn new(difficulty: u32) -> Self {
        Self { difficulty }
    }

    pub fn verify_difficulty(&self, hash: &[u8; 32]) -> bool {
        let target_zeros = self.difficulty as usize;
        
        // Check full bytes
        if !hash.iter().take(target_zeros / 8).all(|&b| b == 0) {
            return false;
        }
        
        // Check remaining bits
        if target_zeros % 8 != 0 {
            let remaining_bits = target_zeros % 8;
            if hash[target_zeros / 8] >> (8 - remaining_bits) != 0 {
                return false;
            }
        }
        
        true
    }

    pub fn mine_block(&self, block: Block) -> Block {
        let block = Arc::new(RwLock::new(block));
        let target_zeros = self.difficulty as usize;
        
        // Use chunk size for better cache utilization
        const CHUNK_SIZE: u64 = 1024;
        let num_threads = rayon::current_num_threads() as u64;
        
        (0..num_threads).into_par_iter().find_any(|&thread_id| {
            let mut local_block = block.read().clone();
            let nonce_base = thread_id * (u64::MAX / num_threads);
            
            for chunk_start in (0..u64::MAX / num_threads).step_by(CHUNK_SIZE as usize) {
                for nonce in 0..CHUNK_SIZE {
                    local_block.nonce = nonce_base + chunk_start + nonce;
                    let hash = local_block.calculate_hash();
                    
                    // Check if we have enough leading zeros
                    if hash.iter().take(target_zeros / 8).all(|&b| b == 0) 
                        && (target_zeros % 8 == 0 
                            || hash[target_zeros / 8] >> (8 - (target_zeros % 8)) == 0) {
                        let mut block = block.write();
                        block.nonce = local_block.nonce;
                        block.hash = hash;
                        return true;
                    }
                }
            }
            false
        });

        let final_block = Arc::try_unwrap(block).unwrap().into_inner();
        
        // Verify the block meets difficulty requirement
        assert!(self.verify_difficulty(&final_block.hash), 
            "Block hash does not meet difficulty requirement");
        
        final_block
    }
} 