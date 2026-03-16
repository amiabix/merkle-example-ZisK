# ZisK Merkle Proof Example

A Merkle inclusion proof verifier running inside the [ZisK](https://github.com/0xPolygonHermez/zisk) zkVM. The guest verifies that a leaf belongs to a Merkle tree using SHA-256 (accelerated by ZisK's built-in precompile), and the host generates a zero-knowledge proof of that verification.

## What It Does

1. Builds an 8-leaf Merkle tree using SHA-256
2. Generates an inclusion proof for leaf 3
3. Runs the verification inside the ZisK VM
4. Generates a VADCOP STARK proof of the verification
5. Verifies the proof

## Project Structure

```
merkle/
├── Cargo.toml              # Workspace
├── guest/
│   ├── Cargo.toml
│   └── src/main.rs         # Runs inside zkVM: verifies Merkle proof
├── host/
│   ├── Cargo.toml
│   ├── build.rs            # Cross-compiles guest to RISC-V ELF
│   └── src/main.rs         # Builds tree, sends input, proves, verifies
└── lib/
    ├── Cargo.toml
    └── src/lib.rs           # Shared types (MerkleProofInput, MerkleResult)
```

## Prerequisites

- [ZisK v0.16.0](https://github.com/0xPolygonHermez/zisk) installed via `ziskup`
- Linux x86_64 (required for proof generation)
- 16 GB RAM minimum, 64 GB recommended

## Run

```bash
cargo run --release
```

```
[1/3] Executing...
      Merkle proof valid: true
      Cycles: 46092
[2/3] Generating proof...
[3/3] Verifying...
      Proven: leaf 3 valid: true
      Proof verified!
```

## How It Works

### Guest (`guest/src/main.rs`)

Runs inside the ZisK VM:

1. Reads `MerkleProofInput` from the host via `io::read()`
2. Hashes the leaf with SHA-256
3. Walks up the tree, hashing with each sibling
4. Compares computed root against expected root
5. Commits the result via `io::commit()` (becomes public output in the proof)

SHA-256 uses the standard `sha2` crate. ZisK automatically intercepts it and routes through its built-in precompile for acceleration.

### Host (`host/src/main.rs`)

Runs natively on your machine:

1. Builds an 8-leaf Merkle tree and generates sibling hashes for leaf 3
2. **Executes** the guest in the VM (fast sanity check, no proof)
3. **Proves** the execution (generates a VADCOP STARK proof)
4. **Verifies** the proof against the verification key

### Shared Types (`lib/src/lib.rs`)

- `MerkleProofInput` - leaf, index, siblings, root (sent to guest)
- `MerkleResult` - root, leaf_index, valid (committed as public output)

## Build Flow

`cargo run --release` does everything:

1. `host/build.rs` cross-compiles the guest to a RISC-V ELF
2. `include_elf!("guest")` embeds the ELF into the host binary
3. The host binary runs: execute, prove, verify

## License

MIT
