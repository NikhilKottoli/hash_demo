use blake2::{Blake2b, Digest};
use blake2::digest::consts::U32;
use parity_scale_codec::Encode;
use std::io::{self, Write};

fn substrate_salted_hash(salt_text: &str, result_text: &str) -> String {
    // Convert text to bytes
    let salt_bytes = salt_text.as_bytes();
    let result_bytes = result_text.as_bytes();

    // Concatenate salt + result into a Vec<u8> (matching your Substrate code)
    let mut salted_input = Vec::new();
    salted_input.extend_from_slice(salt_bytes);
    salted_input.extend_from_slice(result_bytes);

    // SCALE encode the Vec<u8> (this is what hash_of() does)
    let encoded = salted_input.encode();

    // Blake2b-256 hash
    let mut hasher = Blake2b::<U32>::new();
    hasher.update(&encoded);
    let hash_bytes = hasher.finalize();

    hex::encode(hash_bytes)
}

fn read_text(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}

fn main() {
    println!("Substrate-style Salted Hash Generator");
    println!("======================================\n");

    let salt_text = read_text("Enter salt text: ");
    let result_text = read_text("Enter result text: ");

    let hash_hex = substrate_salted_hash(&salt_text, &result_text);
    
    println!("\n✅ Substrate-style salted hash: {}", hash_hex);
    println!("\nNote: This matches Substrate's hash_of() behavior");
    println!("(SCALE encodes Vec<u8> before hashing)");
}
