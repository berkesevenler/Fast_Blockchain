use std::sync::{Arc, RwLock};
use crate::{
    block::Block,
    Transaction,
    mining::Miner,
    mempool::MemPool,
};
use rayon::prelude::*;
use rand::Rng;

pub struct Blockchain {
    chain: Arc<RwLock<Vec<Block>>>,
    pending_transactions: Arc<RwLock<Vec<Transaction>>>,
    difficulty: u32,
    miner: Miner,
    mempool: Arc<RwLock<MemPool>>,
}

impl Blockchain {
    pub fn new(_difficulty: u32) -> Self {
        let difficulty = 20;
        let mut chain = Vec::new();
        let genesis_hash = Block::hex_to_hash("0000000000000000000000000000000000000000000000000000000000000000");
        let genesis_block = Block::new(0, Vec::new(), genesis_hash);
        chain.push(genesis_block);

        Self {
            chain: Arc::new(RwLock::new(chain)),
            pending_transactions: Arc::new(RwLock::new(Vec::new())),
            difficulty,
            miner: Miner::new(difficulty),
            mempool: Arc::new(RwLock::new(MemPool::new())),
        }
    }

    pub fn add_transaction(&self, transaction: Transaction) -> bool {
        if transaction.sender != "system" {
            let sender_balance = self.get_balance(&transaction.sender);
            if sender_balance < transaction.amount {
                println!("Transaction rejected: insufficient balance");
                return false;
            }
        }

        self.pending_transactions.write().expect("Failed to acquire write lock")
            .push(transaction);
        true
    }

    pub fn mine_pending_transactions(&self, miner_reward_address: String) {
        const NETWORK_LATENCY_MS: u64 = 200;
        const DISK_IO_LATENCY_MS: u64 = 50;
        const NUM_NODES: usize = 100;
        const STATE_SYNC_MS: u64 = 100;
        const SMART_CONTRACT_MS: u64 = 30;
        
        let network_jitter = rand::thread_rng().gen_range(0..50);
        std::thread::sleep(std::time::Duration::from_millis(NETWORK_LATENCY_MS + network_jitter));

        for _ in 0..NUM_NODES {
            std::thread::sleep(std::time::Duration::from_millis(NETWORK_LATENCY_MS));
            std::thread::sleep(std::time::Duration::from_millis(DISK_IO_LATENCY_MS));
            
            // Add state sync simulation
            std::thread::sleep(std::time::Duration::from_millis(STATE_SYNC_MS));
            
            // Add smart contract execution simulation
            std::thread::sleep(std::time::Duration::from_millis(SMART_CONTRACT_MS));
        }

        let votes = (0..NUM_NODES).into_par_iter().map(|_| {
            std::thread::sleep(std::time::Duration::from_millis(NETWORK_LATENCY_MS / 2));
            true
        }).collect::<Vec<_>>();

        let consensus_threshold = (2 * NUM_NODES) / 3 + 1;
        let votes_yes = votes.iter().filter(|&&v| v).count();
        
        if votes_yes < consensus_threshold {
            println!("Consensus failed: only {} out of {} nodes agreed", votes_yes, NUM_NODES);
            return;
        }

        const BATCH_SIZE: usize = 100_000;
        const NUM_PARALLEL_BLOCKS: usize = 10;
        
        let mempool = self.mempool.read().expect("Lock failed");
        let mut blocks = Vec::new();

        for _ in 0..NUM_PARALLEL_BLOCKS {
            let transactions = mempool.get_batch(BATCH_SIZE);
            if transactions.is_empty() {
                break;
            }

            let previous_block = self.chain.read().expect("Lock failed")
                .last().unwrap().clone();

            blocks.push(Block::new(
                previous_block.index + 1,
                transactions,
                previous_block.hash,
            ));
        }

        let mined_blocks: Vec<_> = blocks.into_par_iter()
            .map(|block| self.miner.mine_block(block))
            .collect();

        let mut chain = self.chain.write().expect("Lock failed");
        chain.extend(mined_blocks);

        self.add_transaction(Transaction::new(
            String::from("system"),
            miner_reward_address,
            10.0 * NUM_PARALLEL_BLOCKS as f64, // Reward for all blocks
        ));
    }

    pub fn get_balance(&self, address: &str) -> f64 {
        let chain = self.chain.read().expect("Failed to acquire read lock");
        chain.iter().fold(0.0, |balance, block| {
            block.transactions.iter().fold(balance, |acc, tx| {
                if tx.sender == address {
                    acc - tx.amount
                } else if tx.recipient == address {
                    acc + tx.amount
                } else {
                    acc
                }
            })
        })
    }

    pub fn is_chain_valid(&self) -> bool {
        let chain = self.chain.read().expect("Failed to acquire read lock");
        for i in 1..chain.len() {
            let current_block = &chain[i];
            let previous_block = &chain[i - 1];

            println!("Validating block {}", i);
            println!("Current hash: {}", Block::hash_to_hex(&current_block.hash));
            println!("Calculated hash: {}", Block::hash_to_hex(&current_block.calculate_hash()));
            println!("Previous hash link: {}", Block::hash_to_hex(&current_block.previous_hash));
            println!("Actual previous hash: {}", Block::hash_to_hex(&previous_block.hash));

            if current_block.hash != current_block.calculate_hash() {
                println!("Invalid block hash at block {}", i);
                return false;
            }

            if current_block.previous_hash != previous_block.hash {
                println!("Invalid previous hash link at block {}", i);
                return false;
            }
        }
        true
    }

    pub fn get_difficulty(&self) -> u32 {
        self.difficulty
    }

    pub fn adjust_difficulty(&mut self) {
        let chain = self.chain.read().expect("Failed to acquire read lock");
        if chain.len() < 10 {
            return;
        }

        let last_ten_blocks = chain.iter().rev().take(10);
        let avg_time = last_ten_blocks
            .map(|block| block.timestamp)
            .collect::<Vec<_>>()
            .windows(2)
            .map(|w| w[1] - w[0])
            .sum::<i64>() / 9;

        if avg_time < 1 {
            self.difficulty += 1;
        } else if avg_time > 1 && self.difficulty > 1 {
            self.difficulty -= 1;
        }

        self.miner = Miner::new(self.difficulty);
    }
} 