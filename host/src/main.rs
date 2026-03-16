use anyhow::Result;
use merkle_lib::{MerkleProofInput, MerkleResult};
use sha2::{Sha256, Digest};
use zisk_sdk::{ZiskStdin, ElfBinary, ProofOpts, ProverClient, include_elf};

pub const ELF: ElfBinary = include_elf!("guest");

fn main() -> Result<()> {
    let leaves: Vec<Vec<u8>> = (0..8u32)
        .map(|i| format!("leaf_{}", i).into_bytes())
        .collect();

    let tree = build_merkle_tree(&leaves);
    let root = tree[1];

    let index = 3u32;
    let siblings = merkle_proof(&tree, index as usize, leaves.len());

    let input = MerkleProofInput {
        leaf: leaves[index as usize].clone(),
        index,
        siblings,
        root,
    };

    let stdin = ZiskStdin::new();
    stdin.write(&input);

    let client = ProverClient::builder().build().unwrap();
    let (pk, vkey) = client.setup(&ELF)?;

    // Execute
    println!("[1/3] Executing...");
    let result = client.execute(&pk, stdin.clone())?;
    let output: MerkleResult = result.get_public_values()?;
    println!("      Merkle proof valid: {}", output.valid);
    println!("      Cycles: {}", result.get_execution_steps());

    // Prove
    println!("[2/3] Generating proof...");
    let proof_opts = ProofOpts::default().minimal_memory();
    let proof_result = client.prove(&pk, stdin)
        .with_proof_options(proof_opts)
        .run()?;

    // Verify
    println!("[3/3] Verifying...");
    client.verify(proof_result.get_proof(), proof_result.get_publics(), &vkey)?;

    let proven: MerkleResult = proof_result.get_public_values()?;
    println!("      Proven: leaf {} valid: {}", proven.leaf_index, proven.valid);
    println!("      Proof verified!");

    Ok(())
}

fn build_merkle_tree(leaves: &[Vec<u8>]) -> Vec<[u8; 32]> {
    let n = leaves.len();
    let mut tree = vec![[0u8; 32]; 2 * n];
    for (i, leaf) in leaves.iter().enumerate() {
        tree[n + i] = Sha256::digest(leaf).into();
    }
    for i in (1..n).rev() {
        let mut hasher = Sha256::new();
        hasher.update(&tree[2 * i]);
        hasher.update(&tree[2 * i + 1]);
        tree[i] = hasher.finalize().into();
    }
    tree
}

fn merkle_proof(tree: &[[u8; 32]], index: usize, n: usize) -> Vec<[u8; 32]> {
    let mut proof = Vec::new();
    let mut pos = n + index;
    while pos > 1 {
        let sibling = if pos % 2 == 0 { pos + 1 } else { pos - 1 };
        proof.push(tree[sibling]);
        pos /= 2;
    }
    proof
}
