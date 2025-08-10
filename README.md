## fast-blockchain

High-throughput, parallelized Proof-of-Work blockchain prototype written in Rust. This project focuses on performance-oriented data structures, parallel mining, and high-volume transaction throughput with a clear, hackable architecture. It is intended for learning, benchmarking, and experimentation — not for production use.

### Highlights
- **Parallel mining**: Uses Rayon to parallelize nonce search across CPU threads.
- **Efficient hashing**: Uses `blake3` for fast hashing; blocks include a parallelized Merkle root computation.
- **Batch processing**: Mines multiple blocks in parallel from large transaction batches.
- **Lock-efficient concurrency**: `parking_lot::RwLock` and `dashmap` for reduced contention.
- **Deterministic serialization**: Manual `serde` Serialize/Deserialize for `Block`.
- **Benchmarks**: Criterion-based benchmark for mining and TPS.

### Status and scope
- This is a research/teaching prototype. The “consensus” is a simulated voting delay to model network and I/O overheads; cryptographic signing, networking, and persistent storage are out of scope.
- The code prioritizes throughput under controlled assumptions. See Known limitations below for details.

---

## Table of contents
- [Quick start](#quick-start)
- [Usage](#usage)
  - [Library](#library)
  - [Binary example](#binary-example)
- [Architecture](#architecture)
- [Mining and difficulty](#mining-and-difficulty)
- [Mempool and batching](#mempool-and-batching)
- [Benchmarks](#benchmarks)
- [Configuration](#configuration)
- [Validation](#validation)
- [Known limitations](#known-limitations)
- [Roadmap](#roadmap)
- [Development](#development)
- [License](#license)

---

## Quick start

Prerequisites:
- Rust toolchain (Rust 1.70+ recommended): `https://www.rust-lang.org/tools/install`

Build and run the included example in release mode:

```bash
cd fast-blockchain
cargo run --release
```

Run benchmarks:

```bash
cd fast-blockchain
cargo bench
```

Set Rayon worker threads (optional):

```bash
RAYON_NUM_THREADS=$(sysctl -n hw.ncpu) cargo run --release
```

---

## Usage

### Library
Add transactions, mine, and query balances using the library API.

```rust
use fast_blockchain::{Blockchain, Transaction};

fn main() {
    // The argument is currently ignored; see “Mining and difficulty”.
    let blockchain = Blockchain::new(4);

    // Mint initial funds to an account using a system transaction
    blockchain.add_transaction(Transaction::new(
        "system".into(),
        "genesis_account".into(),
        1_000_000.0,
    ));

    // Create user transactions
    for i in 0..1000 {
        blockchain.add_transaction(Transaction::new(
            "genesis_account".into(),
            format!("receiver{}", i),
            1.0,
        ));
    }

    blockchain.mine_pending_transactions("miner".into());

    println!(
        "Genesis balance: {} | Miner balance: {}",
        blockchain.get_balance("genesis_account"),
        blockchain.get_balance("miner"),
    );
    println!("Chain valid: {}", blockchain.is_chain_valid());
}
```

### Binary example
The repository includes an example binary in `src/main.rs` that generates a large batch of transactions and times the mining run, printing TPS.

Run it with:

```bash
cd fast-blockchain
cargo run --release
```

---

## Architecture

Core modules (see `src/`):

- `block.rs`
  - `Block` contains `index`, `timestamp`, `transactions`, `previous_hash`, `hash`, `nonce`, and `merkle_root`.
  - Uses `blake3` for hashing and computes the Merkle root in parallel with Rayon.
  - Provides hex conversion helpers and a small `DashMap`-backed transaction verification cache.

- `transaction.rs`
  - `Transaction` is a simple transfer with `sender`, `recipient`, and `amount`.
  - Pre-computes and caches its own hash. Basic validity checks leverage `Blockchain::get_balance`.

- `mining.rs`
  - `Miner` runs a parallel PoW nonce search across threads with a cache-friendly chunking strategy.
  - Difficulty is expressed as the number of leading zero bits required in the block hash.

- `mempool.rs`
  - `MemPool` stores transactions in a `DashMap` and streams them via a bounded `crossbeam-channel` to support high-rate ingestion and batched mining.

- `blockchain.rs`
  - `Blockchain` owns the chain, mempool, difficulty, and miner.
  - `mine_pending_transactions` simulates network latency, disk I/O, state sync, and naïve voting before mining batches and appending blocks.

### Module export surface
The crate re-exports key types from `lib.rs`:

```rust
pub use block::Block;
pub use blockchain::Blockchain;
pub use mining::Miner;
pub use transaction::Transaction;
pub use mempool::MemPool;
```

---

## Mining and difficulty

- Proof-of-Work target: the first `difficulty` bits of the block hash must be zero.
- Parallel nonce search: each thread explores a disjoint nonce range, iterating in small chunks to improve cache locality.
- Validation: `Miner::verify_difficulty` checks leading zero bytes and bits precisely.

Important note: `Blockchain::new(_difficulty)` currently ignores the provided argument and sets difficulty to `20` internally. You can adjust the default by editing `blockchain.rs` or call `Blockchain::adjust_difficulty()` which retargets based on recent block timestamps.

---

## Mempool and batching

- The mempool uses a `DashMap<[u8; 32], Transaction>` for O(1) lookups and a bounded `crossbeam-channel` to enable backpressure under bursty loads.
- Mining pulls transactions in batches (`BATCH_SIZE`) and mines up to `NUM_PARALLEL_BLOCKS` concurrently, appending all mined blocks to the chain as a group.

Note: At present, `Blockchain::add_transaction` appends to an internal `pending_transactions` list but does not also enqueue into `MemPool`. For realistic batching, you may want to adapt it to also call `MemPool::add_transaction` so mining consumes those transactions.

---

## Benchmarks

Criterion-based benchmarks live in `benches/mining_benchmark.rs`.

Run them with:

```bash
cd fast-blockchain
cargo bench
```

The benchmark covers:
- Mining a single block repeatedly to evaluate PoW performance.
- Generating and ingesting a large transaction set (e.g., 1,000,000) and measuring end-to-end TPS including batch mining.

Tip: Control parallelism via `RAYON_NUM_THREADS` for reproducible results.

---

## Configuration

Tunable parameters (edit in code; future work could promote these to CLI flags or environment variables):

- `blockchain.rs`
  - Consensus/overhead simulation constants: `NETWORK_LATENCY_MS`, `DISK_IO_LATENCY_MS`, `STATE_SYNC_MS`, `SMART_CONTRACT_MS`, `NUM_NODES`.
  - Batching: `BATCH_SIZE`, `NUM_PARALLEL_BLOCKS`.
  - Difficulty default (currently hard-coded to 20 in `Blockchain::new`).

- `mining.rs`
  - `CHUNK_SIZE`: iteration granularity for nonce search.

- Runtime
  - `RAYON_NUM_THREADS`: sets Rayon worker threads.

---

## Validation

`Blockchain::is_chain_valid()` re-hashes blocks and checks that the `previous_hash` links match, printing details for any mismatch. It is intended for debugging and experimentation rather than adversarial environments.

---

## Known limitations

- No cryptographic signatures or UTXO/account state persistence.
- No real P2P networking; “consensus” is simulated delays and unanimous voting.
- `Blockchain::new` ignores the difficulty argument (uses 20 by default).
- `MemPool` is not yet wired to `add_transaction` in `Blockchain`, so mined blocks may not include submitted transactions unless you adapt that path.
- No disk-backed storage; chain is in-memory only.

---

## Roadmap

- Wire `MemPool` into `Blockchain::add_transaction` and mining path.
- Replace simulated consensus with a pluggable engine (e.g., PoW-only, PoS mock, or Raft-style demo).
- Add basic keypairs and signatures (ed25519) for transaction auth.
- Persist chain and mempool to disk (sled or sqlite) with compaction.
- CLI flags for config (difficulty, batch size, threads, latency model).
- Add unit/integration tests and property-based tests (proptest/quickcheck).
- Expose metrics (Prometheus) and tracing spans.

---

## Development

Helpful commands:

```bash
# Format and lint
cargo fmt --all
cargo clippy --all-targets -- -D warnings

# Run
cargo run --release

# Benchmarks
cargo bench
```

### Dependencies
- `blake3`: hashing for transactions and blocks.
- `rayon`: parallel iteration for mining and Merkle calculation.
- `parking_lot`: fast locks; used in the miner.
- `dashmap`: concurrent map for the mempool and caches.
- `crossbeam-channel`: bounded queues for high-throughput ingestion.
- `serde`, `serde_json`, `bincode`: serialization.
- `criterion`: benchmarking harness (dev-dependency).

---

## License

No license file is currently provided. If you plan to publish or accept contributions, add a `LICENSE` (e.g., MIT or Apache-2.0) and reference it here.

