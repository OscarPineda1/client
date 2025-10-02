// Main binary for rust-challenges
// Entry point for running the Rust challenges

use rust_challenges::{hello_rust, advanced_demo};

fn main() {
    println!("🦀 =======================================");
    println!("🦀 RUST CHALLENGES - ELITE PROGRAMMER");
    println!("🦀 =======================================\n");

    // Basic introduction
    hello_rust();
    println!();
    
    // Advanced concepts demo
    println!("🚀 Advanced Rust Features:");
    advanced_demo();
    println!();
    
    // Menu system for different challenges
    show_menu();
}

fn show_menu() {
    println!("📚 Available Challenge Categories:");
    println!("1. 🎯 Fundamentals (Ownership, Borrowing, Lifetimes)");
    println!("2. 🧮 Algorithms (Data Structures, Sorting, Searching)");
    println!("3. 🔄 Concurrency (Threads, Channels, Arc/Mutex)");
    println!("4. ⚡ Async Programming (Tokio, Futures, Streams)");
    println!("5. 📊 Performance (Optimization, Profiling, SIMD)");
    println!("6. 🔧 Advanced (Unsafe, FFI, Macros)");
    println!();
    println!("To run specific challenges:");
    println!("cargo run --bin ownership-demo");
    println!("cargo run --bin concurrency-patterns");
    println!("cargo run --bin algorithm-challenges");
    println!("cargo run --bin performance-optimizer");
    println!();
    println!("To run examples:");
    println!("cargo run --example ownership_basics");
    println!("cargo run --example concurrency_demo");
    println!("cargo run --example async_networking");
    println!("cargo run --example data_structures");
    println!();
    println!("To run benchmarks:");
    println!("cargo bench");
    println!();
    println!("To run tests:");
    println!("cargo test");
    println!();
    println!("🎖️ Ready to become a Rust expert? Choose your path!");
}