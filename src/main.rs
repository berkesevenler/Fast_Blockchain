use fast_blockchain::{Blockchain, Transaction};
use std::time::Instant;

fn main() {
    println!("Starting blockchain...");
    let blockchain = Blockchain::new(4);
    
    // First, create initial balances by mining a genesis transaction
    println!("Creating initial balances...");
    blockchain.add_transaction(Transaction::new(
        String::from("system"),
        String::from("genesis_account"),
        1_000_000.0  // Initial supply
    ));
    blockchain.mine_pending_transactions(String::from("miner"));

    // Create a batch of transactions
    let num_transactions = 100_000;
    println!("Creating {} transactions...", num_transactions);
    
    let start = Instant::now();
    
    // Each sender starts with enough balance from the genesis transaction
    for i in 0..num_transactions {
        blockchain.add_transaction(Transaction::new(
            String::from("genesis_account"),  // All transactions come from the funded account
            format!("receiver{}", i),
            1.0
        ));
    }
    
    println!("Mining blocks...");
    blockchain.mine_pending_transactions(String::from("miner"));
    
    let duration = start.elapsed();
    println!("Processed {} transactions in {:?}", num_transactions, duration);
    println!("TPS: {}", num_transactions as f64 / duration.as_secs_f64());
    
    println!("Genesis account balance: {}", blockchain.get_balance("genesis_account"));
    println!("Miner balance: {}", blockchain.get_balance("miner"));
    println!("Blockchain valid: {}", blockchain.is_chain_valid());
    println!("Current difficulty: {}", blockchain.get_difficulty());
} 