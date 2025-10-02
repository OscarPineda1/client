//! Fundamentals module - Core Rust concepts
//! 
//! Este módulo cubre los conceptos fundamentales de Rust que todo
//! programador debe dominar:
//! - Ownership System
//! - Borrowing & References  
//! - Lifetimes
//! - Pattern Matching
//! - Error Handling

/// Demonstrates the Rust ownership system
pub mod ownership {
    /// Example of ownership transfer (move semantics)
    pub fn ownership_transfer_demo() {
        println!("🔄 Ownership Transfer Demo");
        
        let s1 = String::from("Hello");
        let s2 = s1; // s1 is moved to s2
        
        // println!("{}", s1); // This would cause a compile error!
        println!("s2 owns the string: {}", s2);
        
        // For Copy types, assignment creates a copy instead of move
        let x = 5;
        let y = x; // x is copied, not moved
        println!("x: {}, y: {} (both valid!)", x, y);
    }
    
    /// Example of borrowing with references
    pub fn borrowing_demo() {
        println!("📖 Borrowing Demo");
        
        let s = String::from("hello world");
        
        // Immutable borrow
        let len = calculate_length(&s);
        println!("The length of '{}' is {}.", s, len);
        
        // Mutable borrow
        let mut s = String::from("hello");
        change_string(&mut s);
        println!("Changed string: {}", s);
    }
    
    fn calculate_length(s: &String) -> usize {
        s.len() // s is a reference, so it doesn't take ownership
    }
    
    fn change_string(s: &mut String) {
        s.push_str(", world!");
    }
    
    /// Advanced ownership patterns
    pub fn advanced_ownership() {
        println!("🚀 Advanced Ownership Patterns");
        
        // Multiple immutable borrows are OK
        let s = String::from("multiple borrows");
        let r1 = &s;
        let r2 = &s;
        println!("r1: {}, r2: {}", r1, r2);
        
        // But mutable and immutable borrows can't coexist
        let mut s = String::from("exclusive access");
        {
            let r1 = &mut s;
            r1.push_str(" - modified");
        } // r1 goes out of scope here
        
        let r2 = &s; // Now we can create an immutable borrow
        println!("Final: {}", r2);
    }
}

/// Demonstrates lifetimes in Rust
pub mod lifetimes {
    /// Basic lifetime annotation example
    pub fn lifetime_demo() {
        println!("⏰ Lifetime Demo");
        
        let string1 = String::from("long string is long");
        let result;
        {
            let string2 = String::from("xyz");
            result = longest(&string1, &string2);
            println!("The longest string is: {}", result);
        }
        // result is still valid here because it refers to string1
    }
    
    // Lifetime annotation: both parameters and return value must live at least as long as 'a
    fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
        if x.len() > y.len() {
            x
        } else {
            y
        }
    }
    
    /// Struct with lifetime parameters
    pub struct ImportantExcerpt<'a> {
        part: &'a str,
    }
    
    impl<'a> ImportantExcerpt<'a> {
        pub fn new(text: &'a str) -> Self {
            ImportantExcerpt { part: text }
        }
        
        pub fn announce_and_return_part(&self, announcement: &str) -> &str {
            println!("Attention please: {}", announcement);
            self.part
        }
    }
    
    pub fn struct_lifetime_demo() {
        println!("📝 Struct Lifetime Demo");
        
        let novel = String::from("Call me Ishmael. Some years ago...");
        let first_sentence = novel.split('.').next().expect("Could not find a '.'");
        let excerpt = ImportantExcerpt::new(first_sentence);
        
        let result = excerpt.announce_and_return_part("Important excerpt:");
        println!("Excerpt: {}", result);
    }
}

/// Pattern matching and destructuring
pub mod patterns {
    #[derive(Debug)]
    pub enum Message {
        Quit,
        Move { x: i32, y: i32 },
        Write(String),
        ChangeColor(i32, i32, i32),
    }
    
    pub fn pattern_matching_demo() {
        println!("🎯 Pattern Matching Demo");
        
        let messages = vec![
            Message::Move { x: 10, y: 20 },
            Message::Write(String::from("Hello Rust!")),
            Message::ChangeColor(255, 0, 0),
            Message::Quit,
        ];
        
        for msg in messages {
            process_message(msg);
        }
    }
    
    fn process_message(msg: Message) {
        match msg {
            Message::Quit => {
                println!("  Quit message received");
            }
            Message::Move { x, y } => {
                println!("  Move to coordinates: x={}, y={}", x, y);
            }
            Message::Write(text) => {
                println!("  Write message: {}", text);
            }
            Message::ChangeColor(r, g, b) => {
                println!("  Change color to RGB({}, {}, {})", r, g, b);
            }
        }
    }
    
    /// Advanced pattern matching with guards and ranges
    pub fn advanced_patterns() {
        println!("🔍 Advanced Pattern Matching");
        
        let numbers = vec![1, 13, 25, 35, 50, 100];
        
        for num in numbers {
            match num {
                1..=12 => println!("  {} is a small number", num),
                13..=19 => println!("  {} is a teen number", num),
                x if x % 2 == 0 => println!("  {} is an even number", x),
                x if x > 50 => println!("  {} is a large number", x),
                _ => println!("  {} is just a number", num),
            }
        }
    }
}

/// Error handling with Result and Option
pub mod error_handling {
    use std::fs::File;
    use std::io::ErrorKind;
    
    #[derive(Debug)]
    pub enum CalculationError {
        DivideByZero,
        Overflow,
        InvalidInput(String),
    }
    
    impl std::fmt::Display for CalculationError {
        fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            match self {
                CalculationError::DivideByZero => write!(f, "Cannot divide by zero"),
                CalculationError::Overflow => write!(f, "Calculation resulted in overflow"),
                CalculationError::InvalidInput(msg) => write!(f, "Invalid input: {}", msg),
            }
        }
    }
    
    impl std::error::Error for CalculationError {}
    
    pub fn error_handling_demo() {
        println!("❌ Error Handling Demo");
        
        // Option handling
        let numbers = vec![Some(10), None, Some(20), Some(0)];
        
        for num_opt in numbers {
            match num_opt {
                Some(n) => {
                    match safe_divide(100, n) {
                        Ok(result) => println!("  100 / {} = {}", n, result),
                        Err(e) => println!("  Error: {}", e),
                    }
                }
                None => println!("  No number provided"),
            }
        }
        
        // File handling with match
        match File::open("hello.txt") {
            Ok(_file) => println!("  File opened successfully"),
            Err(error) => match error.kind() {
                ErrorKind::NotFound => println!("  File not found"),
                ErrorKind::PermissionDenied => println!("  Permission denied"),
                other_error => println!("  Problem opening file: {:?}", other_error),
            },
        }
    }
    
    fn safe_divide(a: i32, b: i32) -> Result<f64, CalculationError> {
        if b == 0 {
            return Err(CalculationError::DivideByZero);
        }
        
        Ok(a as f64 / b as f64)
    }
    
    /// Demonstrates the ? operator for error propagation
    pub fn question_mark_demo() -> Result<(), Box<dyn std::error::Error>> {
        println!("❓ Question Mark Operator Demo");
        
        // The ? operator automatically propagates errors
        let _result = safe_divide(10, 2)?;
        println!("  Division succeeded");
        
        // This would propagate the error if it occurred
        let _result2 = safe_divide(10, 0)?;
        println!("  This line won't be reached");
        
        Ok(())
    }
}

/// Run all fundamental demos
pub fn run_all_fundamentals() {
    println!("\n🎯 ========== RUST FUNDAMENTALS ==========");
    
    ownership::ownership_transfer_demo();
    println!();
    
    ownership::borrowing_demo();
    println!();
    
    ownership::advanced_ownership();
    println!();
    
    lifetimes::lifetime_demo();
    println!();
    
    lifetimes::struct_lifetime_demo();
    println!();
    
    patterns::pattern_matching_demo();
    println!();
    
    patterns::advanced_patterns();
    println!();
    
    error_handling::error_handling_demo();
    println!();
    
    if let Err(e) = error_handling::question_mark_demo() {
        println!("Error in question mark demo: {}", e);
    }
    
    println!("🎯 ===== FUNDAMENTALS COMPLETE! =====\n");
}