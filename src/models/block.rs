struct Block {
    hash: u64,
    previous_hash: u64,
    nonce: u64,
    timestamp: Instant,
    content: String,
}
