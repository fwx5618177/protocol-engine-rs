# Protocol Rust - High-Performance Protocol Implementation

[中文](README.md) | **English**

---

## 📋 Core Features

### 1. P2P Network Protocol

- Kademlia DHT routing (160-bit node ID, XOR distance)
- Connection pool (15K concurrent) + TCP server (tokio::spawn)
- Semaphore throttling + nearest neighbor lookup

### 2. Cross-Chain Atomic Swap

- HTLC (Hash Time-Locked Contract)
- Type-safe state machine (Pending → Locked → Completed)
- Cryptographic random + timeout rollback

### 3. High-Frequency Trading Engine

- Self-researched skiplist (390 lines, hierarchical indexing)
- Lock-free queue + BTreeMap order book
- Microsecond-level order matching

---

## 📊 Performance Metrics

| Module         | Metric                 | Industry Standard | This Project | Improvement   |
| -------------- | ---------------------- | ----------------- | ------------ | ------------- |
| Trading Engine | Latency                | <50μs             | 6μs          | **8.3x**      |
| Trading Engine | TPS                    | 1M                | 3.3M         | **3.3x**      |
| Network        | DHT Lookup             | <1ms              | 1.3μs        | **769x**      |
| Network        | Connection Throughput  | 1M/s              | 19.7M/s      | **19.7x**     |
| Network        | Concurrent Connections | -                 | 10K+         | **Tested**    |
| Atomic Swap    | Swap Cycle             | <2min             | 397ns        | **Real-time** |

---

## 🚀 Commands

### Functional Tests (27 tests)

```bash
cargo test
# ✅ 27 passed (7 atomic swap + 6 network + 12 trading + 1 server + 1 doc)
```

### Performance Benchmarks

```bash
# Trading engine: 6μs order matching, 3.3M TPS throughput
cargo bench --bench trading_engine

# Network: 1.3μs DHT lookup, 19.7M/s connection pool
cargo bench --bench network_performance

# Atomic swap: 397ns complete cycle, 4.5M/s throughput
cargo bench --bench atomic_swap_performance

# View reports
open target/criterion/report/index.html
```

### Concurrent Connection Stress Test

```bash
# Test 10,000 concurrent connections
cargo run --example concurrent_limit_test

# Expected output:
# ✅ Successfully established 10,000+ concurrent connections
# ✅ Connection pool status: 10000/15000
# ✅ Average response time: <100μs
```

### Example Demos

```bash
cargo run --example network_demo            # P2P network demo
cargo run --example concurrent_server_demo  # Concurrent TCP server
cargo run --example trading_demo            # Trading engine demo
cargo run --example atomic_swap_demo        # Atomic swap demo
```

---

## 📈 Measured Performance

### Trading Engine

```
Order matching latency:    6.0μs
Batch processing (10K):    3.0ms
Throughput:                3.3M orders/sec
```

### Network Layer

```
DHT routing lookup:        1.3μs
Connection pool throughput: 19.7M connections/sec
Concurrent connection limit: 10,000+ (semaphore control)
Node distance calculation:  294ps
```

### Atomic Swap

```
Complete swap cycle:       397ns
Concurrent swaps (100):    21.8μs
Throughput:                4.5M swaps/sec
```

---

## ⚡ Quick Verification

```bash
cargo test                                   # Functional correctness (27 passed)
cargo bench --bench trading_engine           # Performance validation (~6μs)
cargo run --example concurrent_limit_test    # Concurrency limit (10K+)
```
