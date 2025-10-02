//! Algorithms module - Data structures and algorithms in Rust
//! 
//! Implementaciones optimizadas de estructuras de datos y algoritmos
//! fundamentales, aprovechando las características únicas de Rust.

/// Custom implementations of fundamental data structures
pub mod data_structures {
    use std::fmt::Debug;
    
    /// Generic singly-linked list implementation
    pub struct LinkedList<T> {
        head: Option<Box<Node<T>>>,
    }
    
    struct Node<T> {
        data: T,
        next: Option<Box<Node<T>>>,
    }
    
    impl<T> LinkedList<T> {
        pub fn new() -> Self {
            LinkedList { head: None }
        }
        
        pub fn push(&mut self, data: T) {
            let new_node = Box::new(Node {
                data,
                next: self.head.take(),
            });
            self.head = Some(new_node);
        }
        
        pub fn pop(&mut self) -> Option<T> {
            self.head.take().map(|node| {
                self.head = node.next;
                node.data
            })
        }
        
        pub fn peek(&self) -> Option<&T> {
            self.head.as_ref().map(|node| &node.data)
        }
        
        pub fn is_empty(&self) -> bool {
            self.head.is_none()
        }
    }
    
    impl<T: Debug> std::fmt::Debug for LinkedList<T> {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            let mut current = &self.head;
            write!(f, "[")?;
            let mut first = true;
            
            while let Some(node) = current {
                if !first {
                    write!(f, ", ")?;
                }
                write!(f, "{:?}", node.data)?;
                current = &node.next;
                first = false;
            }
            write!(f, "]")
        }
    }
    
    /// Binary Search Tree implementation
    pub struct BST<T: Ord> {
        root: Option<Box<BSTNode<T>>>,
    }
    
    struct BSTNode<T: Ord> {
        data: T,
        left: Option<Box<BSTNode<T>>>,
        right: Option<Box<BSTNode<T>>>,
    }
    
    impl<T: Ord> BST<T> {
        pub fn new() -> Self {
            BST { root: None }
        }
        
        pub fn insert(&mut self, data: T) {
            self.root = Self::insert_recursive(self.root.take(), data);
        }
        
        fn insert_recursive(node: Option<Box<BSTNode<T>>>, data: T) -> Option<Box<BSTNode<T>>> {
            use std::cmp::Ordering;
            
            match node {
                None => Some(Box::new(BSTNode {
                    data,
                    left: None,
                    right: None,
                })),
                Some(mut node) => {
                    match data.cmp(&node.data) {
                        Ordering::Less => {
                            node.left = Self::insert_recursive(node.left.take(), data);
                        }
                        Ordering::Greater => {
                            node.right = Self::insert_recursive(node.right.take(), data);
                        }
                        Ordering::Equal => {
                            // Don't insert duplicates
                        }
                    }
                    Some(node)
                }
            }
        }
        
        pub fn search(&self, target: &T) -> bool {
            Self::search_recursive(&self.root, target)
        }
        
        fn search_recursive(node: &Option<Box<BSTNode<T>>>, target: &T) -> bool {
            use std::cmp::Ordering;
            
            match node {
                None => false,
                Some(node) => match target.cmp(&node.data) {
                    Ordering::Equal => true,
                    Ordering::Less => Self::search_recursive(&node.left, target),
                    Ordering::Greater => Self::search_recursive(&node.right, target),
                },
            }
        }
        
        pub fn inorder_traversal(&self) -> Vec<&T> {
            let mut result = Vec::new();
            Self::inorder_recursive(&self.root, &mut result);
            result
        }
        
        fn inorder_recursive<'a>(node: &'a Option<Box<BSTNode<T>>>, result: &mut Vec<&'a T>) {
            if let Some(node) = node {
                Self::inorder_recursive(&node.left, result);
                result.push(&node.data);
                Self::inorder_recursive(&node.right, result);
            }
        }
    }
    
    pub fn data_structures_demo() {
        println!("📊 Data Structures Demo");
        
        // LinkedList demo
        let mut list = LinkedList::new();
        list.push(1);
        list.push(2);
        list.push(3);
        println!("  LinkedList: {:?}", list);
        
        while let Some(value) = list.pop() {
            println!("  Popped: {}", value);
        }
        
        // BST demo
        let mut bst = BST::new();
        let values = vec![50, 30, 70, 20, 40, 60, 80];
        
        for value in values {
            bst.insert(value);
        }
        
        println!("  BST inorder traversal: {:?}", bst.inorder_traversal());
        println!("  Search for 40: {}", bst.search(&40));
        println!("  Search for 90: {}", bst.search(&90));
    }
}

/// Sorting algorithms implemented in Rust
pub mod sorting {
    use std::cmp::Ordering;
    
    /// Quick sort implementation
    pub fn quicksort<T: Ord + Clone>(arr: &mut [T]) {
        if arr.len() <= 1 {
            return;
        }
        
        let pivot_index = partition(arr);
        let (left, right) = arr.split_at_mut(pivot_index);
        
        quicksort(left);
        quicksort(&mut right[1..]); // Skip the pivot
    }
    
    fn partition<T: Ord>(arr: &mut [T]) -> usize {
        let pivot_index = arr.len() - 1;
        let mut store_index = 0;
        
        for i in 0..pivot_index {
            if arr[i] <= arr[pivot_index] {
                arr.swap(i, store_index);
                store_index += 1;
            }
        }
        
        arr.swap(store_index, pivot_index);
        store_index
    }
    
    /// Merge sort implementation
    pub fn mergesort<T: Ord + Clone>(arr: Vec<T>) -> Vec<T> {
        if arr.len() <= 1 {
            return arr;
        }
        
        let mid = arr.len() / 2;
        let left = mergesort(arr[..mid].to_vec());
        let right = mergesort(arr[mid..].to_vec());
        
        merge(left, right)
    }
    
    fn merge<T: Ord + Clone>(left: Vec<T>, right: Vec<T>) -> Vec<T> {
        let mut result = Vec::with_capacity(left.len() + right.len());
        let mut left_iter = left.into_iter();
        let mut right_iter = right.into_iter();
        
        let mut left_item = left_iter.next();
        let mut right_item = right_iter.next();
        
        loop {
            match (&left_item, &right_item) {
                (Some(l), Some(r)) => {
                    if l <= r {
                        result.push(left_item.take().unwrap());
                        left_item = left_iter.next();
                    } else {
                        result.push(right_item.take().unwrap());
                        right_item = right_iter.next();
                    }
                }
                (Some(_), None) => {
                    result.push(left_item.take().unwrap());
                    result.extend(left_iter);
                    break;
                }
                (None, Some(_)) => {
                    result.push(right_item.take().unwrap());
                    result.extend(right_iter);
                    break;
                }
                (None, None) => break,
            }
        }
        
        result
    }
    
    /// Heap sort implementation
    pub fn heapsort<T: Ord>(arr: &mut [T]) {
        if arr.len() <= 1 {
            return;
        }
        
        // Build max heap
        let len = arr.len();
        for i in (0..len / 2).rev() {
            heapify(arr, len, i);
        }
        
        // Extract elements from heap one by one
        for i in (1..len).rev() {
            arr.swap(0, i);
            heapify(arr, i, 0);
        }
    }
    
    fn heapify<T: Ord>(arr: &mut [T], heap_size: usize, root: usize) {
        let mut largest = root;
        let left = 2 * root + 1;
        let right = 2 * root + 2;
        
        if left < heap_size && arr[left] > arr[largest] {
            largest = left;
        }
        
        if right < heap_size && arr[right] > arr[largest] {
            largest = right;
        }
        
        if largest != root {
            arr.swap(root, largest);
            heapify(arr, heap_size, largest);
        }
    }
    
    pub fn sorting_demo() {
        println!("🔄 Sorting Algorithms Demo");
        
        let original = vec![64, 34, 25, 12, 22, 11, 90, 88, 76, 50, 42];
        
        // Quick sort
        let mut quicksort_data = original.clone();
        let start = std::time::Instant::now();
        quicksort(&mut quicksort_data);
        let quicksort_time = start.elapsed();
        println!("  Quicksort: {:?} (Time: {:?})", quicksort_data, quicksort_time);
        
        // Merge sort
        let start = std::time::Instant::now();
        let mergesort_data = mergesort(original.clone());
        let mergesort_time = start.elapsed();
        println!("  Mergesort: {:?} (Time: {:?})", mergesort_data, mergesort_time);
        
        // Heap sort
        let mut heapsort_data = original.clone();
        let start = std::time::Instant::now();
        heapsort(&mut heapsort_data);
        let heapsort_time = start.elapsed();
        println!("  Heapsort:  {:?} (Time: {:?})", heapsort_data, heapsort_time);
        
        // Built-in sort for comparison
        let mut builtin_data = original.clone();
        let start = std::time::Instant::now();
        builtin_data.sort();
        let builtin_time = start.elapsed();
        println!("  Built-in:  {:?} (Time: {:?})", builtin_data, builtin_time);
    }
}

/// Graph algorithms
pub mod graph {
    use std::collections::{HashMap, HashSet, VecDeque};
    
    #[derive(Debug, Clone)]
    pub struct Graph {
        adjacency_list: HashMap<i32, Vec<i32>>,
    }
    
    impl Graph {
        pub fn new() -> Self {
            Graph {
                adjacency_list: HashMap::new(),
            }
        }
        
        pub fn add_edge(&mut self, from: i32, to: i32) {
            self.adjacency_list.entry(from).or_insert_with(Vec::new).push(to);
            self.adjacency_list.entry(to).or_insert_with(Vec::new); // Ensure `to` node exists
        }
        
        /// Breadth-First Search
        pub fn bfs(&self, start: i32) -> Vec<i32> {
            let mut visited = HashSet::new();
            let mut queue = VecDeque::new();
            let mut result = Vec::new();
            
            queue.push_back(start);
            visited.insert(start);
            
            while let Some(node) = queue.pop_front() {
                result.push(node);
                
                if let Some(neighbors) = self.adjacency_list.get(&node) {
                    for &neighbor in neighbors {
                        if !visited.contains(&neighbor) {
                            visited.insert(neighbor);
                            queue.push_back(neighbor);
                        }
                    }
                }
            }
            
            result
        }
        
        /// Depth-First Search
        pub fn dfs(&self, start: i32) -> Vec<i32> {
            let mut visited = HashSet::new();
            let mut result = Vec::new();
            
            self.dfs_recursive(start, &mut visited, &mut result);
            result
        }
        
        fn dfs_recursive(&self, node: i32, visited: &mut HashSet<i32>, result: &mut Vec<i32>) {
            visited.insert(node);
            result.push(node);
            
            if let Some(neighbors) = self.adjacency_list.get(&node) {
                for &neighbor in neighbors {
                    if !visited.contains(&neighbor) {
                        self.dfs_recursive(neighbor, visited, result);
                    }
                }
            }
        }
        
        /// Check if the graph has a cycle (for directed graphs)
        pub fn has_cycle(&self) -> bool {
            let mut visited = HashSet::new();
            let mut rec_stack = HashSet::new();
            
            for &node in self.adjacency_list.keys() {
                if !visited.contains(&node) {
                    if self.has_cycle_util(node, &mut visited, &mut rec_stack) {
                        return true;
                    }
                }
            }
            false
        }
        
        fn has_cycle_util(&self, node: i32, visited: &mut HashSet<i32>, rec_stack: &mut HashSet<i32>) -> bool {
            visited.insert(node);
            rec_stack.insert(node);
            
            if let Some(neighbors) = self.adjacency_list.get(&node) {
                for &neighbor in neighbors {
                    if !visited.contains(&neighbor) {
                        if self.has_cycle_util(neighbor, visited, rec_stack) {
                            return true;
                        }
                    } else if rec_stack.contains(&neighbor) {
                        return true;
                    }
                }
            }
            
            rec_stack.remove(&node);
            false
        }
    }
    
    pub fn graph_demo() {
        println!("📈 Graph Algorithms Demo");
        
        let mut graph = Graph::new();
        
        // Build a sample graph
        graph.add_edge(0, 1);
        graph.add_edge(0, 2);
        graph.add_edge(1, 3);
        graph.add_edge(1, 4);
        graph.add_edge(2, 5);
        graph.add_edge(2, 6);
        
        println!("  Graph: {:?}", graph);
        println!("  BFS from 0: {:?}", graph.bfs(0));
        println!("  DFS from 0: {:?}", graph.dfs(0));
        println!("  Has cycle: {}", graph.has_cycle());
        
        // Add a cycle
        graph.add_edge(4, 1);
        println!("  After adding cycle (4->1): Has cycle: {}", graph.has_cycle());
    }
}

/// Run all algorithm demos
pub fn run_all_algorithms() {
    println!("\n🧮 ========== RUST ALGORITHMS ==========");
    
    data_structures::data_structures_demo();
    println!();
    
    sorting::sorting_demo();
    println!();
    
    graph::graph_demo();
    
    println!("🧮 ===== ALGORITHMS COMPLETE! =====\n");
}