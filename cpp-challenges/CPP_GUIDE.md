# ⚡ C++ Performance Programming - Guía Completa

C++ es el lenguaje para cuando necesitas el control absoluto del hardware y el máximo rendimiento posible. Desde sistemas operativos hasta motores de juegos.

## 🎯 ¿Por qué C++ sigue siendo relevante?

- **Performance supremo**: Zero-overhead abstractions
- **Control total**: Memory layout, CPU cache, SIMD
- **Versatilidad**: Embedded systems, HPC, games, finance
- **Longevidad**: 40+ años y sigue evolucionando
- **Salarios premium**: Systems/HPC Engineers $90k-150k+ USD

## 📚 Roadmap de Aprendizaje

### Nivel 1: Modern C++ Fundamentals (Semana 1-2)

#### Core Modern Features

- [ ] **Smart Pointers** (unique_ptr, shared_ptr)
- [ ] **RAII Pattern**
- [ ] **Move Semantics**
- [ ] **Lambda Expressions**
- [ ] **Range-based for loops**

#### Memory Management

- [ ] **Stack vs Heap**
- [ ] **Memory alignment**
- [ ] **Custom allocators**
- [ ] **Memory pools**

### Nivel 2: Advanced C++ (Semana 3-4)

#### Template Metaprogramming

- [ ] **Template specialization**
- [ ] **SFINAE patterns**
- [ ] **Concepts (C++20)**
- [ ] **Variadic templates**
- [ ] **Type traits**

#### Concurrency & Parallelism

- [ ] **std::thread**
- [ ] **std::atomic**
- [ ] **Lock-free programming**
- [ ] **OpenMP**
- [ ] **Parallel algorithms**

### Nivel 3: Performance Optimization (Semana 5-6)

#### Low-level Optimization

- [ ] **CPU cache optimization**
- [ ] **SIMD instructions**
- [ ] **Branch prediction**
- [ ] **Memory prefetching**
- [ ] **Compiler optimizations**

#### Profiling & Analysis

- [ ] **Performance profiling**
- [ ] **Memory profiling**
- [ ] **Assembly inspection**
- [ ] **Benchmark frameworks**

### Nivel 4: Systems Programming (Semana 7-8)

#### Operating System Interfaces

- [ ] **System calls**
- [ ] **Memory mapping**
- [ ] **Inter-process communication**
- [ ] **Network programming**
- [ ] **Device drivers (basic)**

#### Advanced Projects

- [ ] **Custom memory allocator**
- [ ] **Thread pool implementation**
- [ ] **Lock-free data structures**
- [ ] **Mini operating system kernel**

## 🔧 Estructura del Proyecto

```
cpp-challenges/
├── CMakeLists.txt             # Build configuration
├── include/                   # Header files
│   ├── algorithms/           # Algorithm implementations
│   ├── data_structures/      # Custom data structures
│   ├── memory/               # Memory management
│   ├── concurrency/          # Threading utilities
│   └── performance/          # Performance utilities
├── src/                      # Implementation files
│   ├── algorithms/           # Algorithm sources
│   ├── data_structures/      # Data structure sources
│   ├── examples/             # Example programs
│   ├── benchmarks/           # Performance benchmarks
│   └── tests/                # Unit tests
├── external/                 # Third-party libraries
├── build/                    # Build directory
├── docs/                     # Documentation
└── scripts/                  # Build scripts
```

## 🚀 Comandos Esenciales

### CMake Build System

```bash
# Configure build
cmake -B build -S . -DCMAKE_BUILD_TYPE=Release

# Compile
cmake --build build --config Release

# Run tests
cd build && ctest --verbose

# Install
cmake --install build
```

### Compilation Options

```bash
# Debug build with symbols
g++ -std=c++23 -g -O0 -Wall -Wextra -fsanitize=address

# Release build optimized
g++ -std=c++23 -O3 -DNDEBUG -march=native -flto

# Profile-guided optimization
g++ -fprofile-generate -O2 main.cpp -o main
./main  # Run with typical data
g++ -fprofile-use -O3 main.cpp -o main
```

### Analysis Tools

```bash
# Memory analysis
valgrind --tool=memcheck --leak-check=full ./program

# Performance profiling
perf record ./program
perf report

# Static analysis
clang-static-analyzer
cppcheck --enable=all src/
```

## 🧪 Laboratorios Prácticos

### Lab 1: Memory Management Mastery

```cpp
// Custom Memory Pool Allocator
#include <memory>
#include <cstddef>
#include <new>

template<size_t BlockSize, size_t NumBlocks>
class MemoryPool {
private:
    alignas(std::max_align_t) char memory_[BlockSize * NumBlocks];
    bool used_[NumBlocks];
    size_t next_free_ = 0;

public:
    MemoryPool() {
        std::fill(std::begin(used_), std::end(used_), false);
    }

    void* allocate(size_t size) {
        if (size > BlockSize) {
            throw std::bad_alloc{};
        }

        // Find free block
        for (size_t i = next_free_; i < NumBlocks; ++i) {
            if (!used_[i]) {
                used_[i] = true;
                next_free_ = i + 1;
                return &memory_[i * BlockSize];
            }
        }

        // Search from beginning
        for (size_t i = 0; i < next_free_; ++i) {
            if (!used_[i]) {
                used_[i] = true;
                next_free_ = i + 1;
                return &memory_[i * BlockSize];
            }
        }

        throw std::bad_alloc{};
    }

    void deallocate(void* ptr) noexcept {
        if (!ptr) return;

        auto* char_ptr = static_cast<char*>(ptr);
        if (char_ptr < memory_ || char_ptr >= memory_ + sizeof(memory_)) {
            return; // Not from this pool
        }

        size_t index = (char_ptr - memory_) / BlockSize;
        if (index < NumBlocks) {
            used_[index] = false;
            next_free_ = std::min(next_free_, index);
        }
    }
};

// RAII Wrapper
template<typename T, size_t BlockSize = sizeof(T), size_t NumBlocks = 1024>
class PoolAllocator {
private:
    static MemoryPool<BlockSize, NumBlocks> pool_;

public:
    using value_type = T;

    template<typename U>
    struct rebind {
        using other = PoolAllocator<U, BlockSize, NumBlocks>;
    };

    T* allocate(size_t n) {
        if (n == 1) {
            return static_cast<T*>(pool_.allocate(sizeof(T)));
        }
        return static_cast<T*>(::operator new(n * sizeof(T)));
    }

    void deallocate(T* ptr, size_t n) noexcept {
        if (n == 1) {
            pool_.deallocate(ptr);
        } else {
            ::operator delete(ptr);
        }
    }
};

template<typename T, size_t BlockSize, size_t NumBlocks>
MemoryPool<BlockSize, NumBlocks> PoolAllocator<T, BlockSize, NumBlocks>::pool_;
```

### Lab 2: Lock-free Data Structures

```cpp
// Lock-free Queue Implementation
#include <atomic>
#include <memory>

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
        while (Node* old_head = head_.load()) {
            head_.store(old_head->next);
            delete old_head;
        }
    }

    void enqueue(T item) {
        Node* new_node = new Node;
        T* data = new T(std::move(item));
        new_node->data.store(data);

        while (true) {
            Node* last = tail_.load();
            Node* next = last->next.load();

            if (last == tail_.load()) { // Consistent state?
                if (next == nullptr) {
                    // Try to swing next pointer to new node
                    if (last->next.compare_exchange_weak(next, new_node)) {
                        // Succeeded, try to swing tail to new node
                        tail_.compare_exchange_weak(last, new_node);
                        break;
                    }
                } else {
                    // Help advance tail
                    tail_.compare_exchange_weak(last, next);
                }
            }
        }
    }

    bool dequeue(T& result) {
        while (true) {
            Node* first = head_.load();
            Node* last = tail_.load();
            Node* next = first->next.load();

            if (first == head_.load()) { // Consistent state?
                if (first == last) {
                    if (next == nullptr) {
                        return false; // Empty queue
                    }
                    // Help advance tail
                    tail_.compare_exchange_weak(last, next);
                } else {
                    if (next == nullptr) {
                        continue; // Inconsistent state, retry
                    }

                    // Read data before trying to modify head
                    T* data = next->data.load();
                    if (data == nullptr) {
                        continue; // Node being processed by another thread
                    }

                    // Try to swing head to next node
                    if (head_.compare_exchange_weak(first, next)) {
                        result = *data;
                        delete data;
                        delete first;
                        return true;
                    }
                }
            }
        }
    }
};
```

### Lab 3: SIMD Optimization

```cpp
// SIMD-optimized Vector Operations
#include <immintrin.h>
#include <vector>
#include <cassert>

class SIMDVectorOps {
public:
    // Add two vectors using AVX2
    static void add_vectors_avx2(const float* a, const float* b, float* result, size_t size) {
        assert(size % 8 == 0); // Must be multiple of 8 for AVX2

        for (size_t i = 0; i < size; i += 8) {
            __m256 va = _mm256_load_ps(&a[i]);
            __m256 vb = _mm256_load_ps(&b[i]);
            __m256 vr = _mm256_add_ps(va, vb);
            _mm256_store_ps(&result[i], vr);
        }
    }

    // Dot product using AVX2
    static float dot_product_avx2(const float* a, const float* b, size_t size) {
        assert(size % 8 == 0);

        __m256 sum = _mm256_setzero_ps();

        for (size_t i = 0; i < size; i += 8) {
            __m256 va = _mm256_load_ps(&a[i]);
            __m256 vb = _mm256_load_ps(&b[i]);
            __m256 prod = _mm256_mul_ps(va, vb);
            sum = _mm256_add_ps(sum, prod);
        }

        // Horizontal sum of 8 floats
        __m128 hi = _mm256_extractf128_ps(sum, 1);
        __m128 lo = _mm256_extractf128_ps(sum, 0);
        __m128 sum128 = _mm_add_ps(hi, lo);

        sum128 = _mm_hadd_ps(sum128, sum128);
        sum128 = _mm_hadd_ps(sum128, sum128);

        return _mm_cvtss_f32(sum128);
    }

    // Matrix multiplication with cache optimization
    static void matrix_multiply_optimized(
        const float* A, const float* B, float* C,
        size_t M, size_t N, size_t K) {

        constexpr size_t BLOCK_SIZE = 64;

        // Block-wise multiplication for cache efficiency
        for (size_t i = 0; i < M; i += BLOCK_SIZE) {
            for (size_t j = 0; j < N; j += BLOCK_SIZE) {
                for (size_t k = 0; k < K; k += BLOCK_SIZE) {

                    size_t max_i = std::min(i + BLOCK_SIZE, M);
                    size_t max_j = std::min(j + BLOCK_SIZE, N);
                    size_t max_k = std::min(k + BLOCK_SIZE, K);

                    // Multiply blocks
                    for (size_t ii = i; ii < max_i; ++ii) {
                        for (size_t jj = j; jj < max_j; jj += 8) {
                            __m256 c_vals = _mm256_load_ps(&C[ii * N + jj]);

                            for (size_t kk = k; kk < max_k; ++kk) {
                                __m256 a_val = _mm256_broadcast_ss(&A[ii * K + kk]);
                                __m256 b_vals = _mm256_load_ps(&B[kk * N + jj]);
                                __m256 prod = _mm256_mul_ps(a_val, b_vals);
                                c_vals = _mm256_add_ps(c_vals, prod);
                            }

                            _mm256_store_ps(&C[ii * N + jj], c_vals);
                        }
                    }
                }
            }
        }
    }
};
```

## 📈 Proyectos por Complejidad

### 🟢 Principiante

#### Smart Pointer Implementation

- [ ] **unique_ptr clone**
- [ ] **shared_ptr clone**
- [ ] **Reference counting**
- [ ] **RAII principles**

#### Template Library

- [ ] **Generic containers**
- [ ] **Algorithm templates**
- [ ] **Type traits**
- [ ] **SFINAE usage**

### 🟡 Intermedio

#### High-Performance JSON Parser

- [ ] **SIMD string processing**
- [ ] **Memory pooling**
- [ ] **Zero-copy parsing**
- [ ] **Benchmark vs existing**

#### Thread Pool Framework

- [ ] **Work stealing queue**
- [ ] **Priority scheduling**
- [ ] **Exception handling**
- [ ] **Performance monitoring**

### 🔴 Avanzado

#### Database Storage Engine

- [ ] **B+ tree implementation**
- [ ] **Page management**
- [ ] **WAL (Write-Ahead Logging)**
- [ ] **Concurrency control**
- [ ] **Buffer pool manager**

#### 3D Graphics Engine

- [ ] **Scene graph**
- [ ] **Shader management**
- [ ] **Frustum culling**
- [ ] **Memory management**
- [ ] **Multithreaded rendering**

### ⚫ Expert Level

#### Operating System Kernel

- [ ] **Boot loader**
- [ ] **Memory management**
- [ ] **Process scheduling**
- [ ] **Device drivers**
- [ ] **File system**
- [ ] **Network stack**

## 🛠️ Desarrollo Toolchain

### Compilers & Build

- **GCC 12+** - GNU Compiler Collection
- **Clang 15+** - LLVM compiler
- **MSVC 2022** - Microsoft compiler
- **CMake** - Build system
- **Ninja** - Fast build tool

### Libraries Esenciales

- **Boost** - Portable C++ libraries
- **Eigen** - Linear algebra
- **Intel TBB** - Threading Building Blocks
- **Google Benchmark** - Microbenchmarking
- **Catch2/GoogleTest** - Testing frameworks

### Profiling & Analysis

- **Intel VTune** - Performance profiler
- **Valgrind** - Memory debugger
- **AddressSanitizer** - Memory error detector
- **ThreadSanitizer** - Data race detector
- **Perf** - Linux profiler

### Development Tools

- **GDB** - GNU Debugger
- **Clang-tidy** - Static analyzer
- **Clang-format** - Code formatter
- **Include-what-you-use** - Header analyzer

## 📊 Performance Benchmarks

### Memory Performance

- [ ] **Cache hit rate**: > 95%
- [ ] **Memory bandwidth**: > 80% theoretical peak
- [ ] **Allocation speed**: < 10ns per allocation
- [ ] **Memory fragmentation**: < 5%

### Computational Performance

- [ ] **SIMD utilization**: > 80%
- [ ] **CPU utilization**: > 90%
- [ ] **IPC (Instructions per cycle)**: > 2.0
- [ ] **Branch prediction**: > 95% accuracy

## 🎖️ Milestones de Progreso

### 🥉 C++ Fundamentals

- [ ] RAII pattern mastery
- [ ] Smart pointers usage
- [ ] Template basics
- [ ] Modern C++ features

### 🥈 C++ Developer

- [ ] Template metaprogramming
- [ ] Concurrency patterns
- [ ] Performance optimization
- [ ] Memory management expertise

### 🥇 C++ Expert

- [ ] Systems programming
- [ ] Low-level optimization
- [ ] Architecture design
- [ ] Performance engineering

## 💡 Best Practices

### Memory Management

```cpp
// ✅ Good: RAII pattern
class ResourceManager {
private:
    std::unique_ptr<Resource> resource_;
public:
    ResourceManager() : resource_(std::make_unique<Resource>()) {}
    // Destructor automatically called, resource cleaned up
};

// ✅ Good: Move semantics
class LargeObject {
    std::vector<int> data_;
public:
    LargeObject(LargeObject&& other) noexcept
        : data_(std::move(other.data_)) {}

    LargeObject& operator=(LargeObject&& other) noexcept {
        if (this != &other) {
            data_ = std::move(other.data_);
        }
        return *this;
    }
};
```

### Performance Optimization

```cpp
// ✅ Good: Cache-friendly data layout
struct AoS {  // Array of Structures - bad for cache
    float x, y, z;
    int id;
    bool active;
};

struct SoA {  // Structure of Arrays - good for cache
    std::vector<float> x, y, z;
    std::vector<int> id;
    std::vector<bool> active;
};

// ✅ Good: Compiler optimization hints
[[likely]]   if (common_condition) { /* ... */ }
[[unlikely]] if (rare_error) { /* ... */ }

// Hot path optimization
inline __attribute__((always_inline))
float fast_sqrt(float x) {
    return _mm_cvtss_f32(_mm_sqrt_ss(_mm_set_ss(x)));
}
```

### Template Design

```cpp
// ✅ Good: Concepts for clear requirements (C++20)
template<typename T>
concept Arithmetic = std::is_arithmetic_v<T>;

template<Arithmetic T>
T add(T a, T b) {
    return a + b;
}

// ✅ Good: SFINAE for template specialization
template<typename T>
std::enable_if_t<std::is_integral_v<T>, T>
fast_divide_by_two(T value) {
    return value >> 1;  // Bit shift for integers
}

template<typename T>
std::enable_if_t<std::is_floating_point_v<T>, T>
fast_divide_by_two(T value) {
    return value * 0.5f;  // Multiplication for floats
}
```

## 📚 Recursos de Estudio

### Libros Esenciales

1. **"Effective Modern C++"** - Scott Meyers
2. **"C++ Concurrency in Action"** - Anthony Williams
3. **"Optimized C++"** - Kurt Guntheroth
4. **"Computer Systems: A Programmer's Perspective"** - Bryant & O'Hallaron

### Documentación

- **cppreference.com** - Comprehensive reference
- **ISO C++ Standards** - Official specifications
- **Compiler Explorer** - Assembly analysis
- **Quick Bench** - Online benchmarking

### Conferencias

- **CppCon** - Annual C++ conference
- **C++ Now** - Advanced C++ topics
- **Meeting C++** - European conference
- **Core C++** - Israeli conference

## 🎯 Proyecto Capstone: Game Engine

```cpp
// High-performance 3D engine architecture
namespace Engine {
    class ECS {  // Entity Component System
        // Memory-efficient component storage
        // Cache-friendly iteration
        // Multi-threaded system updates
    };

    class Renderer {
        // Vulkan/D3D12 backend
        // Command buffer recording
        // GPU memory management
        // Multi-threaded rendering
    };

    class Physics {
        // SIMD collision detection
        // Spatial partitioning
        // Constraint solving
        // Parallel integration
    };
}

// Target metrics:
// - 60+ FPS with 100k entities
// - < 16ms frame time (95th percentile)
// - < 2GB memory usage
// - 90%+ GPU utilization
```

---

C++ te da superpoderes para controlar cada bit y cada ciclo de CPU. ¡Power and responsibility! ⚡🔥✨
