// Main library entry point for rust-challenges
// This file provides the core functionality and exports modules

//! # Rust Challenges
//! 
//! Una colección completa de desafíos avanzados de Rust diseñados para
//! llevarte desde principiante hasta experto en programming systems.
//!
//! ## Módulos principales:
//! - `fundamentals`: Ownership, borrowing, lifetimes
//! - `algorithms`: Estructuras de datos y algoritmos optimizados
//! - `concurrency`: Programación concurrente y paralela
//! - `async_programming`: Async/await y programación asíncrona
//! - `performance`: Optimización y análisis de rendimiento
//! - `advanced`: Unsafe code, FFI, y temas avanzados

pub mod fundamentals;
pub mod algorithms;
pub mod concurrency;
pub mod async_programming;
pub mod performance;
pub mod advanced;

// Re-exports for convenience
pub use fundamentals::*;
pub use algorithms::*;
pub use concurrency::*;

/// Utility function to demonstrate basic Rust concepts
pub fn hello_rust() {
    println!("🦀 Welcome to Rust Challenges!");
    println!("Prepare for the most rewarding programming journey!");
    
    // Demonstrate ownership
    let message = String::from("Rust gives you superpowers! 🚀");
    take_ownership(message);
    // Note: `message` can't be used here anymore - ownership was moved!
    
    // Demonstrate borrowing
    let another_message = String::from("Master Rust, master the future!");
    borrow_string(&another_message);
    println!("Still can use: {}", another_message); // Still valid!
}

fn take_ownership(s: String) {
    println!("Taking ownership: {}", s);
    // s goes out of scope and is dropped here
}

fn borrow_string(s: &String) {
    println!("Borrowing: {}", s);
    // s is a reference, original owner keeps ownership
}

/// Demonstrate some advanced Rust features
pub fn advanced_demo() {
    // Generic function with trait bounds
    fn process_data<T: std::fmt::Display + Clone>(data: &[T]) -> Vec<T> {
        data.iter()
            .filter(|_| true) // Placeholder filter
            .cloned()
            .collect()
    }
    
    let numbers = vec![1, 2, 3, 4, 5];
    let processed = process_data(&numbers);
    println!("Processed: {:?}", processed);
    
    // Pattern matching
    let config = Some("production");
    match config {
        Some("development") => println!("Development mode"),
        Some("production") => println!("Production mode"),
        Some(other) => println!("Unknown mode: {}", other),
        None => println!("No configuration"),
    }
    
    // Closure with move semantics
    let multiplier = 10;
    let closure = move |x: i32| x * multiplier;
    println!("Closure result: {}", closure(5));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_functionality() {
        // This test ensures our basic setup works
        hello_rust();
        advanced_demo();
    }
    
    #[test]
    fn test_ownership_concepts() {
        let original = String::from("test");
        let borrowed = &original;
        assert_eq!(borrowed, "test");
        assert_eq!(original, "test"); // original still valid
    }
}