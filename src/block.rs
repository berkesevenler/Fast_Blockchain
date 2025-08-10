use serde::{Serialize, Deserialize};
use chrono::Utc;
use crate::Transaction;
use blake3::Hasher;
use hex;
use dashmap::DashMap;
use rayon::prelude::*;

#[derive(Debug, Clone)]
pub struct Block {
    pub index: u64,
    pub timestamp: i64,
    pub transactions: Vec<Transaction>,
    pub previous_hash: [u8; 32],
    pub hash: [u8; 32],
    pub nonce: u64,
    pub merkle_root: [u8; 32],
    transaction_cache: DashMap<[u8; 32], bool>,
}

impl Block {
    pub fn new(index: u64, transactions: Vec<Transaction>, previous_hash: [u8; 32]) -> Self {
        let mut block = Block {
            index,
            timestamp: Utc::now().timestamp(),
            merkle_root: Self::calculate_merkle_root(&transactions),
            transactions,
            previous_hash,
            hash: [0; 32],
            nonce: 0,
            transaction_cache: DashMap::new(),
        };
        block.hash = block.calculate_hash();
        block
    }

    fn calculate_merkle_root(transactions: &[Transaction]) -> [u8; 32] {
        if transactions.is_empty() {
            return [0; 32];
        }

        let mut hashes: Vec<[u8; 32]> = transactions.par_iter()
            .map(|tx| tx.get_hash())
            .collect();

        while hashes.len() > 1 {
            hashes = hashes.par_chunks(2)
                .map(|chunk| {
                    let mut hasher = Hasher::new();
                    hasher.update(&chunk[0]);
                    if chunk.len() > 1 {
                        hasher.update(&chunk[1]);
                    } else {
                        hasher.update(&chunk[0]); // Duplicate if odd
                    }
                    *hasher.finalize().as_bytes()
                })
                .collect();
        }

        hashes[0]
    }

    pub fn calculate_hash(&self) -> [u8; 32] {
        let mut hasher = Hasher::new();
        hasher.update(&self.index.to_le_bytes());
        hasher.update(&self.timestamp.to_le_bytes());
        hasher.update(&self.nonce.to_le_bytes());
        hasher.update(&self.previous_hash);
        hasher.update(&self.merkle_root);
        *hasher.finalize().as_bytes()
    }

    // Helper methods for hash conversion
    pub fn hash_to_hex(hash: &[u8; 32]) -> String {
        hex::encode(hash)
    }

    pub fn hex_to_hash(hex: &str) -> [u8; 32] {
        let mut hash = [0u8; 32];
        hex::decode_to_slice(hex, &mut hash).expect("Invalid hex string");
        hash
    }

    pub fn verify_transaction(&self, tx_hash: &[u8; 32]) -> bool {
        if let Some(verified) = self.transaction_cache.get(tx_hash) {
            return *verified;
        }
        
        let verified = self.transactions.iter()
            .any(|tx| tx.get_hash() == *tx_hash);
        
        self.transaction_cache.insert(*tx_hash, verified);
        verified
    }
}

// Manual Serialize implementation
impl Serialize for Block {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut state = serializer.serialize_struct("Block", 7)?;
        state.serialize_field("index", &self.index)?;
        state.serialize_field("timestamp", &self.timestamp)?;
        state.serialize_field("transactions", &self.transactions)?;
        state.serialize_field("previous_hash", &self.previous_hash)?;
        state.serialize_field("hash", &self.hash)?;
        state.serialize_field("nonce", &self.nonce)?;
        state.serialize_field("merkle_root", &self.merkle_root)?;
        state.end()
    }
}

// Manual Deserialize implementation
impl<'de> Deserialize<'de> for Block {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(field_identifier, rename_all = "snake_case")]
        enum Field { Index, Timestamp, Transactions, PreviousHash, Hash, Nonce, MerkleRoot }

        struct BlockVisitor;

        impl<'de> serde::de::Visitor<'de> for BlockVisitor {
            type Value = Block;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("struct Block")
            }

            fn visit_map<V>(self, mut map: V) -> Result<Block, V::Error>
            where
                V: serde::de::MapAccess<'de>,
            {
                let mut index = None;
                let mut timestamp = None;
                let mut transactions = None;
                let mut previous_hash = None;
                let mut hash = None;
                let mut nonce = None;
                let mut merkle_root = None;

                while let Some(key) = map.next_key()? {
                    match key {
                        Field::Index => index = Some(map.next_value()?),
                        Field::Timestamp => timestamp = Some(map.next_value()?),
                        Field::Transactions => transactions = Some(map.next_value()?),
                        Field::PreviousHash => previous_hash = Some(map.next_value()?),
                        Field::Hash => hash = Some(map.next_value()?),
                        Field::Nonce => nonce = Some(map.next_value()?),
                        Field::MerkleRoot => merkle_root = Some(map.next_value()?),
                    }
                }

                Ok(Block {
                    index: index.ok_or_else(|| serde::de::Error::missing_field("index"))?,
                    timestamp: timestamp.ok_or_else(|| serde::de::Error::missing_field("timestamp"))?,
                    transactions: transactions.ok_or_else(|| serde::de::Error::missing_field("transactions"))?,
                    previous_hash: previous_hash.ok_or_else(|| serde::de::Error::missing_field("previous_hash"))?,
                    hash: hash.ok_or_else(|| serde::de::Error::missing_field("hash"))?,
                    nonce: nonce.ok_or_else(|| serde::de::Error::missing_field("nonce"))?,
                    merkle_root: merkle_root.ok_or_else(|| serde::de::Error::missing_field("merkle_root"))?,
                    transaction_cache: DashMap::new(),
                })
            }
        }

        deserializer.deserialize_struct("Block", 
            &["index", "timestamp", "transactions", "previous_hash", "hash", "nonce", "merkle_root"],
            BlockVisitor)
    }
} 