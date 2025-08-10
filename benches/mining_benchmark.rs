use criterion::{black_box, criterion_group, criterion_main, Criterion};
use fast_blockchain::{Block, Transaction, Blockchain};
use std::time::Instant;
use rayon::prelude::*;

// Add your benchmarking code here
pub fn mining_benchmark(c: &mut Criterion) {
    // Test mining single blocks
    c.bench_function("mine_single_block", |b| {
        let blockchain = Blockchain::new(4); // difficulty of 4
        let transaction = Transaction::new(
            String::from("sender"),
            String::from("receiver"),
            100.0
        );
        b.iter(|| {
            blockchain.add_transaction(black_box(transaction.clone()));
            blockchain.mine_pending_transactions(String::from("miner"));
        });
    });

    // Test TPS with batch processing
    c.bench_function("transactions_per_second", |b| {
        b.iter_custom(|iters| {
            let blockchain = Blockchain::new(4); 
            let num_transactions = 1_000_000; // Test with 1M transactions
            
            // Create test transactions in parallel
            let transactions: Vec<_> = (0..num_transactions).into_par_iter()
                .map(|i| Transaction::new(
                    format!("sender{}", i),
                    format!("receiver{}", i),
                    1.0
                ))
                .collect();

            let start = Instant::now();
            
            // Add transactions in parallel
            transactions.par_iter().for_each(|tx| {
                blockchain.add_transaction(tx.clone());
            });

            blockchain.mine_pending_transactions(String::from("miner"));
            let duration = start.elapsed();

            println!("Processed {} transactions in {:?}", num_transactions, duration);
            println!("TPS: {}", num_transactions as f64 / duration.as_secs_f64());

            duration
        });
    });
}

criterion_group!(benches, mining_benchmark);
criterion_main!(benches); 