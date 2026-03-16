#![no_main]
ziskos::entrypoint!(main);

use merkle_lib::{MerkleProofInput, MerkleResult};
use sha2::{Sha256, Digest};
use ziskos::io;

fn main() {
    let input: MerkleProofInput = io::read();

    let mut current: [u8; 32] = Sha256::digest(&input.leaf).into();

    for (i, sibling) in input.siblings.iter().enumerate() {
        let mut hasher = Sha256::new();
        if (input.index >> i) & 1 == 0 {
            hasher.update(&current);
            hasher.update(sibling);
        } else {
            hasher.update(sibling);
            hasher.update(&current);
        }
        current = hasher.finalize().into();
    }

    let valid = current == input.root;

    io::commit(&MerkleResult {
        root: input.root,
        leaf_index: input.index,
        valid,
    });
}
