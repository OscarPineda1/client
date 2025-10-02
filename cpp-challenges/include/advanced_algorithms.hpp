/**
 * @file advanced_algorithms.hpp
 * @brief Advanced algorithm implementations with modern C++ features
 * 
 * This header contains high-performance implementations of advanced algorithms
 * using C++20/23 features including concepts, ranges, and SIMD optimization.
 */

#pragma once

#include <algorithm>
#include <array>
#include <concepts>
#include <execution>
#include <memory>
#include <ranges>
#include <span>
#include <type_traits>
#include <vector>

#ifdef __has_include
    #if __has_include(<immintrin.h>)
        #include <immintrin.h>
        #define HAS_SIMD 1
    #endif
#endif

namespace advanced_algorithms {

// Concepts for algorithm requirements
template<typename T>
concept Sortable = std::totally_ordered<T> && std::movable<T>;

template<typename T>
concept Numeric = std::integral<T> || std::floating_point<T>;

template<typename Range>
concept SortableRange = std::ranges::random_access_range<Range> && 
                       Sortable<std::ranges::range_value_t<Range>>;

/**
 * @brief Hybrid QuickSort with Introsort fallback and small array optimization
 * 
 * This implementation combines QuickSort with HeapSort (Introsort) to guarantee
 * O(n log n) worst-case performance while maintaining QuickSort's average-case speed.
 * Uses insertion sort for small subarrays to optimize performance.
 * 
 * @tparam Range A random access range type
 * @tparam Compare Comparison function object type
 * @param range The range to sort
 * @param comp Comparison function (defaults to std::less)
 */
template<SortableRange Range, typename Compare = std::less<>>
constexpr void hybrid_quicksort(Range&& range, Compare comp = {}) {
    using value_type = std::ranges::range_value_t<Range>;
    constexpr size_t INSERTION_SORT_THRESHOLD = 16;
    constexpr size_t INTROSORT_DEPTH_LIMIT = 2;
    
    auto first = std::ranges::begin(range);
    auto last = std::ranges::end(range);
    auto size = std::distance(first, last);
    
    if (size <= 1) return;
    
    // Calculate maximum recursion depth for introsort
    size_t max_depth = static_cast<size_t>(std::bit_width(static_cast<size_t>(size))) * INTROSORT_DEPTH_LIMIT;
    
    hybrid_quicksort_impl(first, last, max_depth, comp);
}

/**
 * @brief Cache-aware merge sort optimized for modern CPUs
 * 
 * This implementation uses cache-blocking techniques and memory prefetching
 * to optimize performance on modern CPU architectures.
 */
template<SortableRange Range, typename Compare = std::less<>>
void cache_aware_mergesort(Range&& range, Compare comp = {}) {
    using value_type = std::ranges::range_value_t<Range>;
    
    auto size = std::ranges::size(range);
    if (size <= 1) return;
    
    // Use cache-friendly block size (typically L2 cache size / 2)
    constexpr size_t CACHE_BLOCK_SIZE = 32768 / sizeof(value_type);
    
    std::vector<value_type> temp(size);
    cache_mergesort_impl(std::ranges::begin(range), size, temp.data(), comp);
}

/**
 * @brief SIMD-optimized parallel sum reduction
 * 
 * Uses SIMD instructions when available and falls back to standard algorithms
 * for maximum portability while maintaining high performance.
 */
template<std::ranges::contiguous_range Range>
requires Numeric<std::ranges::range_value_t<Range>>
auto simd_parallel_sum(const Range& range) -> std::ranges::range_value_t<Range> {
    using value_type = std::ranges::range_value_t<Range>;
    
    if (std::ranges::empty(range)) {
        return value_type{};
    }
    
#ifdef HAS_SIMD
    if constexpr (std::same_as<value_type, float>) {
        return simd_sum_float(std::ranges::data(range), std::ranges::size(range));
    } else if constexpr (std::same_as<value_type, double>) {
        return simd_sum_double(std::ranges::data(range), std::ranges::size(range));
    }
#endif
    
    // Fallback to parallel standard algorithm
    return std::reduce(std::execution::par_unseq, 
                      std::ranges::begin(range), 
                      std::ranges::end(range), 
                      value_type{});
}

/**
 * @brief Advanced string matching using Boyer-Moore-Horspool with bad character heuristic
 * 
 * Optimized for modern architectures with SIMD acceleration for character comparisons.
 */
class StringMatcher {
private:
    std::string pattern_;
    std::array<size_t, 256> bad_char_table_{};
    
public:
    explicit StringMatcher(std::string_view pattern) : pattern_(pattern) {
        precompute_bad_char_table();
    }
    
    /**
     * @brief Find all occurrences of pattern in text
     * @param text The text to search in
     * @return Vector of indices where pattern occurs
     */
    std::vector<size_t> find_all(std::string_view text) const;
    
    /**
     * @brief Find first occurrence of pattern in text
     * @param text The text to search in
     * @return Index of first occurrence, or std::string_view::npos if not found
     */
    size_t find_first(std::string_view text) const;

private:
    void precompute_bad_char_table();
    
#ifdef HAS_SIMD
    bool simd_compare(const char* text, size_t pos) const;
#endif
};

/**
 * @brief High-performance graph algorithms with modern C++ design
 */
template<typename VertexType = size_t, typename WeightType = int>
requires std::totally_ordered<VertexType> && Numeric<WeightType>
class Graph {
public:
    struct Edge {
        VertexType from, to;
        WeightType weight;
        
        auto operator<=>(const Edge&) const = default;
    };
    
    using AdjacencyList = std::vector<std::vector<Edge>>;
    
private:
    AdjacencyList adjacency_list_;
    size_t vertex_count_;
    
public:
    explicit Graph(size_t vertex_count) 
        : adjacency_list_(vertex_count), vertex_count_(vertex_count) {}
    
    void add_edge(VertexType from, VertexType to, WeightType weight = WeightType{1}) {
        adjacency_list_[from].emplace_back(from, to, weight);
    }
    
    /**
     * @brief Dijkstra's shortest path with priority queue optimization
     */
    std::vector<WeightType> dijkstra(VertexType source) const;
    
    /**
     * @brief A* pathfinding with custom heuristic
     */
    template<typename Heuristic>
    std::vector<VertexType> a_star(VertexType start, VertexType goal, Heuristic&& h) const;
    
    /**
     * @brief Strongly connected components using Tarjan's algorithm
     */
    std::vector<std::vector<VertexType>> tarjan_scc() const;
    
    /**
     * @brief Maximum flow using Dinic's algorithm
     */
    WeightType max_flow(VertexType source, VertexType sink) const;
};

/**
 * @brief Lock-free concurrent data structures
 */
namespace concurrent {

/**
 * @brief Lock-free queue using hazard pointers for memory management
 */
template<typename T>
class LockFreeQueue {
private:
    struct Node {
        std::atomic<T*> data{nullptr};
        std::atomic<Node*> next{nullptr};
    };
    
    std::atomic<Node*> head_;
    std::atomic<Node*> tail_;
    
public:
    LockFreeQueue() {
        Node* dummy = new Node;
        head_.store(dummy);
        tail_.store(dummy);
    }
    
    ~LockFreeQueue() {
        // Cleanup implementation with hazard pointers
        cleanup();
    }
    
    void enqueue(T item);
    bool dequeue(T& result);
    
private:
    void cleanup();
};

/**
 * @brief High-performance thread pool with work stealing
 */
class ThreadPool {
private:
    class WorkStealingQueue;
    
    std::vector<std::unique_ptr<WorkStealingQueue>> queues_;
    std::vector<std::thread> threads_;
    std::atomic<bool> done_{false};
    
public:
    explicit ThreadPool(size_t thread_count = std::thread::hardware_concurrency());
    ~ThreadPool();
    
    template<typename Callable, typename... Args>
    auto submit(Callable&& func, Args&&... args) 
        -> std::future<std::invoke_result_t<Callable, Args...>>;
    
    void shutdown();
    
private:
    void worker_thread(size_t index);
};

} // namespace concurrent

/**
 * @brief Memory-efficient data structures
 */
namespace memory_efficient {

/**
 * @brief Compressed sparse row matrix for large sparse matrices
 */
template<Numeric T>
class CSRMatrix {
private:
    std::vector<T> values_;
    std::vector<size_t> column_indices_;
    std::vector<size_t> row_pointers_;
    size_t rows_, cols_;
    
public:
    CSRMatrix(size_t rows, size_t cols) : rows_(rows), cols_(cols) {
        row_pointers_.reserve(rows + 1);
        row_pointers_.push_back(0);
    }
    
    void add_element(size_t row, size_t col, T value);
    T get_element(size_t row, size_t col) const;
    void finalize();
    
    // Matrix-vector multiplication optimized for cache efficiency
    std::vector<T> multiply(const std::vector<T>& vector) const;
};

/**
 * @brief Bloom filter with configurable false positive rate
 */
template<typename T, typename Hasher = std::hash<T>>
class BloomFilter {
private:
    std::vector<bool> bit_array_;
    size_t hash_count_;
    Hasher hasher_;
    
public:
    BloomFilter(size_t expected_elements, double false_positive_rate);
    
    void insert(const T& element);
    bool might_contain(const T& element) const;
    void clear();
    
    double current_false_positive_rate() const;
};

} // namespace memory_efficient

// Implementation details in separate files
#include "impl/sorting_impl.hpp"
#include "impl/graph_impl.hpp"
#include "impl/concurrent_impl.hpp"
#include "impl/memory_efficient_impl.hpp"

} // namespace advanced_algorithms