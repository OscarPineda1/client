//! Concurrency module - Thread-safe programming in Rust
//! 
//! Demuestra las poderosas abstracciones de concurrencia de Rust,
//! incluyendo threads, channels, Arc/Mutex, y patrones avanzados.

use std::sync::{Arc, Mutex, mpsc, RwLock};
use std::thread;
use std::time::Duration;
use std::collections::HashMap;

/// Basic threading examples
pub mod basic_threads {
    use super::*;
    
    pub fn basic_thread_demo() {
        println!("🧵 Basic Threading Demo");
        
        // Spawn a simple thread
        let handle = thread::spawn(|| {
            for i in 1..5 {
                println!("  Thread: Count {}", i);
                thread::sleep(Duration::from_millis(100));
            }
        });
        
        // Main thread work
        for i in 1..3 {
            println!("  Main: Count {}", i);
            thread::sleep(Duration::from_millis(150));
        }
        
        // Wait for thread to complete
        handle.join().unwrap();
        println!("  All threads completed!");
    }
    
    pub fn thread_with_data() {
        println!("📦 Thread with Data Transfer");
        
        let data = vec![1, 2, 3, 4, 5];
        
        // Move data into thread
        let handle = thread::spawn(move || {
            let sum: i32 = data.iter().sum();
            println!("  Thread calculated sum: {}", sum);
            sum
        });
        
        // Get result from thread
        let result = handle.join().unwrap();
        println!("  Main received result: {}", result);
    }
    
    pub fn multiple_threads() {
        println!("🔢 Multiple Threads Demo");
        
        let mut handles = vec![];
        
        for i in 0..5 {
            let handle = thread::spawn(move || {
                let id = i;
                println!("  Thread {} started", id);
                thread::sleep(Duration::from_millis(100 * (id as u64 + 1)));
                println!("  Thread {} finished", id);
                id * id
            });
            handles.push(handle);
        }
        
        // Collect results
        let results: Vec<i32> = handles.into_iter()
            .map(|handle| handle.join().unwrap())
            .collect();
        
        println!("  Results: {:?}", results);
    }
}

/// Message passing with channels
pub mod channels {
    use super::*;
    
    pub fn basic_channel_demo() {
        println!("📨 Basic Channel Demo");
        
        let (tx, rx) = mpsc::channel();
        
        thread::spawn(move || {
            let messages = vec![
                "Hello", "from", "the", "spawned", "thread"
            ];
            
            for msg in messages {
                tx.send(msg).unwrap();
                thread::sleep(Duration::from_millis(100));
            }
        });
        
        // Receive messages
        for received in rx {
            println!("  Received: {}", received);
        }
    }
    
    pub fn multiple_producers() {
        println!("🏭 Multiple Producers Demo");
        
        let (tx, rx) = mpsc::channel();
        
        // Create multiple producers
        for i in 0..3 {
            let tx_clone = tx.clone();
            thread::spawn(move || {
                for j in 0..3 {
                    let msg = format!("Producer {} - Message {}", i, j);
                    tx_clone.send(msg).unwrap();
                    thread::sleep(Duration::from_millis(100));
                }
            });
        }
        
        // Drop the original sender
        drop(tx);
        
        // Receive all messages
        for received in rx {
            println!("  {}", received);
        }
    }
    
    pub fn bounded_channel_demo() {
        println!("📊 Bounded Channel Demo");
        
        let (tx, rx) = mpsc::sync_channel(2); // Bounded channel with capacity 2
        
        let producer = thread::spawn(move || {
            for i in 0..5 {
                println!("  Sending: {}", i);
                tx.send(i).unwrap();
                println!("  Sent: {}", i);
                thread::sleep(Duration::from_millis(50));
            }
        });
        
        thread::sleep(Duration::from_millis(200)); // Let producer get ahead
        
        let consumer = thread::spawn(move || {
            for received in rx {
                println!("  Received: {}", received);
                thread::sleep(Duration::from_millis(150)); // Slow consumer
            }
        });
        
        producer.join().unwrap();
        consumer.join().unwrap();
    }
}

/// Shared state with Arc and Mutex
pub mod shared_state {
    use super::*;
    
    pub fn mutex_demo() {
        println!("🔒 Mutex Demo");
        
        let counter = Arc::new(Mutex::new(0));
        let mut handles = vec![];
        
        for _ in 0..10 {
            let counter = Arc::clone(&counter);
            let handle = thread::spawn(move || {
                for _ in 0..100 {
                    let mut num = counter.lock().unwrap();
                    *num += 1;
                }
            });
            handles.push(handle);
        }
        
        for handle in handles {
            handle.join().unwrap();
        }
        
        println!("  Final counter value: {}", *counter.lock().unwrap());
    }
    
    pub fn rwlock_demo() {
        println!("📖 RwLock Demo");
        
        let data = Arc::new(RwLock::new(HashMap::new()));
        let mut handles = vec![];
        
        // Writer threads
        for i in 0..3 {
            let data = Arc::clone(&data);
            let handle = thread::spawn(move || {
                let mut map = data.write().unwrap();
                map.insert(format!("key{}", i), i * 10);
                println!("  Writer {} inserted key{} = {}", i, i, i * 10);
            });
            handles.push(handle);
        }
        
        // Reader threads
        for i in 0..5 {
            let data = Arc::clone(&data);
            let handle = thread::spawn(move || {
                thread::sleep(Duration::from_millis(50)); // Let writers finish
                let map = data.read().unwrap();
                println!("  Reader {} sees {} entries", i, map.len());
                for (key, value) in map.iter() {
                    println!("    {}: {}", key, value);
                }
            });
            handles.push(handle);
        }
        
        for handle in handles {
            handle.join().unwrap();
        }
    }
    
    pub fn deadlock_prevention_demo() {
        println!("💀 Deadlock Prevention Demo");
        
        let mutex1 = Arc::new(Mutex::new(1));
        let mutex2 = Arc::new(Mutex::new(2));
        
        let m1_clone = Arc::clone(&mutex1);
        let m2_clone = Arc::clone(&mutex2);
        
        let handle1 = thread::spawn(move || {
            // Always acquire locks in the same order to prevent deadlock
            let _guard1 = m1_clone.lock().unwrap();
            println!("  Thread 1: Acquired mutex1");
            thread::sleep(Duration::from_millis(50));
            
            let _guard2 = m2_clone.lock().unwrap();
            println!("  Thread 1: Acquired mutex2");
        });
        
        let handle2 = thread::spawn(move || {
            // Same order here - prevents deadlock
            let _guard1 = mutex1.lock().unwrap();
            println!("  Thread 2: Acquired mutex1");
            thread::sleep(Duration::from_millis(50));
            
            let _guard2 = mutex2.lock().unwrap();
            println!("  Thread 2: Acquired mutex2");
        });
        
        handle1.join().unwrap();
        handle2.join().unwrap();
        println!("  No deadlock occurred!");
    }
}

/// Advanced concurrency patterns
pub mod advanced_patterns {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    
    /// Worker pool pattern
    pub struct ThreadPool {
        workers: Vec<Worker>,
        sender: mpsc::Sender<Job>,
    }
    
    type Job = Box<dyn FnOnce() + Send + 'static>;
    
    struct Worker {
        id: usize,
        thread: thread::JoinHandle<()>,
    }
    
    impl ThreadPool {
        pub fn new(size: usize) -> ThreadPool {
            assert!(size > 0);
            
            let (sender, receiver) = mpsc::channel();
            let receiver = Arc::new(Mutex::new(receiver));
            
            let mut workers = Vec::with_capacity(size);
            
            for id in 0..size {
                workers.push(Worker::new(id, Arc::clone(&receiver)));
            }
            
            ThreadPool { workers, sender }
        }
        
        pub fn execute<F>(&self, f: F)
        where
            F: FnOnce() + Send + 'static,
        {
            let job = Box::new(f);
            self.sender.send(job).unwrap();
        }
    }
    
    impl Worker {
        fn new(id: usize, receiver: Arc<Mutex<mpsc::Receiver<Job>>>) -> Worker {
            let thread = thread::spawn(move || {
                loop {
                    let job = receiver.lock().unwrap().recv();
                    
                    match job {
                        Ok(job) => {
                            println!("  Worker {} executing job", id);
                            job();
                        }
                        Err(_) => {
                            println!("  Worker {} shutting down", id);
                            break;
                        }
                    }
                }
            });
            
            Worker { id, thread }
        }
    }
    
    pub fn thread_pool_demo() {
        println!("👥 Thread Pool Demo");
        
        let pool = ThreadPool::new(3);
        
        for i in 0..7 {
            pool.execute(move || {
                println!("    Task {} starting", i);
                thread::sleep(Duration::from_millis(200));
                println!("    Task {} completed", i);
            });
        }
        
        // Give tasks time to complete
        thread::sleep(Duration::from_millis(1500));
    }
    
    /// Atomic operations demo
    pub fn atomic_demo() {
        println!("⚛️ Atomic Operations Demo");
        
        let counter = Arc::new(AtomicUsize::new(0));
        let mut handles = vec![];
        
        for _ in 0..10 {
            let counter = Arc::clone(&counter);
            let handle = thread::spawn(move || {
                for _ in 0..1000 {
                    counter.fetch_add(1, Ordering::SeqCst);
                }
            });
            handles.push(handle);
        }
        
        for handle in handles {
            handle.join().unwrap();
        }
        
        println!("  Final atomic counter: {}", counter.load(Ordering::SeqCst));
    }
    
    /// Producer-Consumer pattern with bounded buffer
    pub fn producer_consumer_demo() {
        println!("🏭📦 Producer-Consumer Demo");
        
        let buffer_size = 5;
        let (tx, rx) = mpsc::sync_channel(buffer_size);
        
        // Producer
        let producer = thread::spawn(move || {
            for i in 0..10 {
                println!("  Producing item {}", i);
                tx.send(i).unwrap();
                thread::sleep(Duration::from_millis(100));
            }
        });
        
        // Consumer
        let consumer = thread::spawn(move || {
            for item in rx {
                println!("  Consuming item {}", item);
                thread::sleep(Duration::from_millis(150)); // Slower consumer
            }
        });
        
        producer.join().unwrap();
        consumer.join().unwrap();
    }
}

/// Basic parallel processing with standard library
pub mod parallel_processing {
    use std::thread;
    use std::sync::{Arc, Mutex};
    
    pub fn parallel_iteration_demo() {
        println!("⚡ Parallel Iteration Demo");
        
        let numbers: Vec<i32> = (0..100000).collect();
        
        // Sequential processing
        let start = std::time::Instant::now();
        let sum_sequential: i32 = numbers.iter().map(|&x| x * x).sum();
        let sequential_time = start.elapsed();
        
        // Manual parallel processing with threads
        let start = std::time::Instant::now();
        let sum_parallel = parallel_sum_of_squares(&numbers);
        let parallel_time = start.elapsed();
        
        println!("  Sequential sum: {} (Time: {:?})", sum_sequential, sequential_time);
        println!("  Parallel sum:   {} (Time: {:?})", sum_parallel, parallel_time);
        
        if parallel_time.as_nanos() > 0 {
            println!("  Speedup: {:.2}x", sequential_time.as_nanos() as f64 / parallel_time.as_nanos() as f64);
        }
    }
    
    fn parallel_sum_of_squares(numbers: &[i32]) -> i32 {
        let num_threads = 4;
        let chunk_size = numbers.len() / num_threads;
        let sum = Arc::new(Mutex::new(0));
        let mut handles = vec![];
        
        for i in 0..num_threads {
            let start = i * chunk_size;
            let end = if i == num_threads - 1 { numbers.len() } else { (i + 1) * chunk_size };
            let chunk = numbers[start..end].to_vec();
            let sum_clone = Arc::clone(&sum);
            
            let handle = thread::spawn(move || {
                let local_sum: i32 = chunk.iter().map(|&x| x * x).sum();
                let mut global_sum = sum_clone.lock().unwrap();
                *global_sum += local_sum;
            });
            
            handles.push(handle);
        }
        
        for handle in handles {
            handle.join().unwrap();
        }
        
        let result = *sum.lock().unwrap();
        result
    }
    
    pub fn parallel_sorting_demo() {
        println!("🔄 Parallel Sorting Demo");
        
        let mut data: Vec<i32> = (0..10000).rev().collect(); // Reverse sorted
        let mut data_parallel = data.clone();
        
        // Sequential sort
        let start = std::time::Instant::now();
        data.sort();
        let sequential_time = start.elapsed();
        
        // Standard library sort (which is already optimized)
        let start = std::time::Instant::now();
        data_parallel.sort();
        let parallel_time = start.elapsed();
        
        println!("  Sequential sort time: {:?}", sequential_time);
        println!("  Optimized sort time:  {:?}", parallel_time);
        
        // Verify both are sorted correctly
        assert_eq!(data, data_parallel);
        println!("  ✅ Both sorts produced identical results");
    }
}

/// Run all concurrency demos
pub fn run_all_concurrency() {
    println!("\n🔄 ========== RUST CONCURRENCY ==========");
    
    basic_threads::basic_thread_demo();
    println!();
    
    basic_threads::thread_with_data();
    println!();
    
    basic_threads::multiple_threads();
    println!();
    
    channels::basic_channel_demo();
    println!();
    
    channels::multiple_producers();
    println!();
    
    channels::bounded_channel_demo();
    println!();
    
    shared_state::mutex_demo();
    println!();
    
    shared_state::rwlock_demo();
    println!();
    
    shared_state::deadlock_prevention_demo();
    println!();
    
    advanced_patterns::thread_pool_demo();
    println!();
    
    advanced_patterns::atomic_demo();
    println!();
    
    advanced_patterns::producer_consumer_demo();
    println!();
    
    parallel_processing::parallel_iteration_demo();
    println!();
    
    parallel_processing::parallel_sorting_demo();
    
    println!("🔄 ===== CONCURRENCY COMPLETE! =====\n");
}