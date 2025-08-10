use dashmap::DashMap;
use crate::Transaction;
use crossbeam_channel::{bounded, Sender, Receiver};

pub struct MemPool {
    transactions: DashMap<[u8; 32], Transaction>,
    tx_sender: Sender<Transaction>,
    tx_receiver: Receiver<Transaction>,
}

impl MemPool {
    pub fn new() -> Self {
        let (tx_sender, tx_receiver) = bounded(1_000_000); 
        Self {
            transactions: DashMap::new(),
            tx_sender,
            tx_receiver,
        }
    }

    pub fn add_transaction(&self, tx: Transaction) -> bool {
        let hash = tx.get_hash();
        self.transactions.insert(hash, tx.clone());
        self.tx_sender.try_send(tx).is_ok()
    }

    pub fn get_batch(&self, max_size: usize) -> Vec<Transaction> {
        let mut batch = Vec::with_capacity(max_size);
        while batch.len() < max_size {
            if let Ok(tx) = self.tx_receiver.try_recv() {
                batch.push(tx);
            } else {
                break;
            }
        }
        batch
    }

    pub fn has_transaction(&self, tx_hash: &[u8; 32]) -> bool {
        self.transactions.contains_key(tx_hash)
    }
} 