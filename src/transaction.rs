use serde::{Serialize, Deserialize};
use blake3::Hasher;
use crate::Blockchain;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub sender: String,
    pub recipient: String,
    pub amount: f64,
    cached_hash: [u8; 32],
}

impl Transaction {
    pub fn new(sender: String, recipient: String, amount: f64) -> Self {
        let mut tx = Self {
            sender,
            recipient,
            amount,
            cached_hash: [0; 32],
        };
        tx.cached_hash = tx.calculate_hash();
        tx
    }

    fn calculate_hash(&self) -> [u8; 32] {
        let mut hasher = Hasher::new();
        hasher.update(self.sender.as_bytes());
        hasher.update(self.recipient.as_bytes());
        hasher.update(&self.amount.to_le_bytes());
        *hasher.finalize().as_bytes()
    }

    pub fn hash_into(&self, hasher: &mut Hasher) {
        hasher.update(&self.cached_hash);
    }

    pub fn is_valid(&self, blockchain: &Blockchain) -> bool {
        // System transactions (mining rewards) are always valid
        if self.sender == "system" {
            return true;
        }

        // Check if sender has enough balance
        let sender_balance = blockchain.get_balance(&self.sender);
        if sender_balance < self.amount {
            return false;
        }

        true
    }

    pub fn get_hash(&self) -> [u8; 32] {
        self.cached_hash
    }
} 