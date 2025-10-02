//! Concurrency demonstration
//! 
//! Shows various concurrency patterns and thread safety in Rust

use rust_challenges::concurrency;

fn main() {
    println!("🔄 Concurrency Demo");
    println!("===================\n");
    
    // Run concurrency demos
    concurrency::run_all_concurrency();
    
    println!("🧵 Concurrency Mastery Complete!");
    println!("Challenge: Build a concurrent web crawler!");
}