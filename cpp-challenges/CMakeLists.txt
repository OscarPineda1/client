cmake_minimum_required(VERSION 3.20)
project(CPPChallenges VERSION 1.0.0 LANGUAGES CXX)

# Set C++ standard
set(CMAKE_CXX_STANDARD 23)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

# Enable testing
enable_testing()

# Compiler-specific options
if(MSVC)
    add_compile_options(/W4 /WX /permissive- /Zc:__cplusplus)
    add_compile_definitions(_CRT_SECURE_NO_WARNINGS)
else()
    add_compile_options(-Wall -Wextra -Wpedantic -Werror)
    add_compile_options(-march=native -mtune=native)
endif()

# Build types
set(CMAKE_CXX_FLAGS_DEBUG "-g -O0 -DDEBUG")
set(CMAKE_CXX_FLAGS_RELEASE "-O3 -DNDEBUG -flto")
set(CMAKE_CXX_FLAGS_RELWITHDEBINFO "-O2 -g -DNDEBUG")

# Find packages
find_package(Threads REQUIRED)

# Try to find optional packages
find_package(Boost QUIET COMPONENTS system thread filesystem)
find_package(benchmark QUIET)
find_package(GTest QUIET)

# Include directories
include_directories(${CMAKE_SOURCE_DIR}/include)
include_directories(${CMAKE_SOURCE_DIR}/external)

# Subdirectories
add_subdirectory(src/algorithms)
add_subdirectory(src/data_structures)
add_subdirectory(src/performance)
add_subdirectory(src/memory_management)
add_subdirectory(src/concurrency)
add_subdirectory(src/system_programming)

# Main executable
add_executable(cpp_challenges
    src/main.cpp
)

target_link_libraries(cpp_challenges
    algorithms
    data_structures
    performance
    memory_management
    concurrency
    system_programming
    Threads::Threads
)

# Benchmarks (if Google Benchmark is available)
if(benchmark_FOUND)
    add_executable(benchmarks
        benchmarks/algorithm_benchmarks.cpp
        benchmarks/data_structure_benchmarks.cpp
        benchmarks/memory_benchmarks.cpp
    )
    
    target_link_libraries(benchmarks
        algorithms
        data_structures
        performance
        memory_management
        benchmark::benchmark
        Threads::Threads
    )
endif()

# Tests (if Google Test is available)
if(GTest_FOUND)
    add_executable(tests
        tests/algorithm_tests.cpp
        tests/data_structure_tests.cpp
        tests/performance_tests.cpp
    )
    
    target_link_libraries(tests
        algorithms
        data_structures
        performance
        memory_management
        GTest::GTest
        GTest::Main
        Threads::Threads
    )
    
    add_test(NAME UnitTests COMMAND tests)
endif()

# Install rules
install(TARGETS cpp_challenges DESTINATION bin)

# Package configuration
set(CPACK_PACKAGE_NAME "CPPChallenges")
set(CPACK_PACKAGE_VERSION "${PROJECT_VERSION}")
set(CPACK_PACKAGE_DESCRIPTION "Advanced C++ Programming Challenges")
include(CPack)