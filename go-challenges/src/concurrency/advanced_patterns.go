// Advanced Concurrency Patterns in Go
// ===================================
//
// This package demonstrates advanced concurrency patterns including:
// - Worker pools with different strategies
// - Pipeline processing
// - Fan-out/Fan-in patterns
// - Rate limiting and circuit breakers
// - Context-based cancellation
// - Lock-free data structures

package concurrency

import (
	"context"
	"fmt"
	"log"
	"math/rand"
	"runtime"
	"sync"
	"sync/atomic"
	"time"
)

// Job represents a unit of work
type Job struct {
	ID       int
	Data     interface{}
	Priority int
	Timeout  time.Duration
}

// Result represents the result of a job
type Result struct {
	JobID int
	Data  interface{}
	Error error
}

// WorkerPool implements a high-performance worker pool
type WorkerPool struct {
	workerCount int
	jobQueue    chan Job
	resultQueue chan Result
	done        chan struct{}
	wg          sync.WaitGroup
	ctx         context.Context
	cancel      context.CancelFunc
}

// NewWorkerPool creates a new worker pool
func NewWorkerPool(workerCount, queueSize int) *WorkerPool {
	ctx, cancel := context.WithCancel(context.Background())
	
	return &WorkerPool{
		workerCount: workerCount,
		jobQueue:    make(chan Job, queueSize),
		resultQueue: make(chan Result, queueSize),
		done:        make(chan struct{}),
		ctx:         ctx,
		cancel:      cancel,
	}
}

// Start begins processing jobs
func (wp *WorkerPool) Start() {
	for i := 0; i < wp.workerCount; i++ {
		wp.wg.Add(1)
		go wp.worker(i)
	}
	
	log.Printf("Worker pool started with %d workers", wp.workerCount)
}

// worker processes jobs from the queue
func (wp *WorkerPool) worker(id int) {
	defer wp.wg.Done()
	
	for {
		select {
		case job := <-wp.jobQueue:
			result := wp.processJob(job)
			
			select {
			case wp.resultQueue <- result:
			case <-wp.ctx.Done():
				return
			}
			
		case <-wp.ctx.Done():
			log.Printf("Worker %d shutting down", id)
			return
		}
	}
}

// processJob simulates job processing
func (wp *WorkerPool) processJob(job Job) Result {
	// Simulate work with timeout
	ctx, cancel := context.WithTimeout(wp.ctx, job.Timeout)
	defer cancel()
	
	// Simulate processing time
	processingTime := time.Duration(rand.Intn(100)) * time.Millisecond
	
	select {
	case <-time.After(processingTime):
		// Job completed successfully
		return Result{
			JobID: job.ID,
			Data:  fmt.Sprintf("Processed job %d with data: %v", job.ID, job.Data),
			Error: nil,
		}
	case <-ctx.Done():
		// Job timed out
		return Result{
			JobID: job.ID,
			Data:  nil,
			Error: fmt.Errorf("job %d timed out", job.ID),
		}
	}
}

// SubmitJob adds a job to the queue
func (wp *WorkerPool) SubmitJob(job Job) error {
	select {
	case wp.jobQueue <- job:
		return nil
	case <-wp.ctx.Done():
		return fmt.Errorf("worker pool is shutting down")
	}
}

// GetResult retrieves a result from the result queue
func (wp *WorkerPool) GetResult() (Result, bool) {
	select {
	case result := <-wp.resultQueue:
		return result, true
	case <-wp.ctx.Done():
		return Result{}, false
	}
}

// Stop gracefully shuts down the worker pool
func (wp *WorkerPool) Stop() {
	close(wp.jobQueue)
	wp.cancel()
	wp.wg.Wait()
	close(wp.resultQueue)
	close(wp.done)
	log.Println("Worker pool stopped")
}

// Pipeline represents a processing pipeline
type Pipeline struct {
	stages []Stage
	input  chan interface{}
	output chan interface{}
	done   chan struct{}
}

// Stage represents a pipeline stage
type Stage func(interface{}) interface{}

// NewPipeline creates a new processing pipeline
func NewPipeline(bufferSize int, stages ...Stage) *Pipeline {
	return &Pipeline{
		stages: stages,
		input:  make(chan interface{}, bufferSize),
		output: make(chan interface{}, bufferSize),
		done:   make(chan struct{}),
	}
}

// Start begins pipeline processing
func (p *Pipeline) Start() {
	go func() {
		defer close(p.output)
		
		// Create intermediate channels
		channels := make([]chan interface{}, len(p.stages)+1)
		channels[0] = p.input
		
		for i := 1; i < len(channels); i++ {
			channels[i] = make(chan interface{}, 100)
		}
		
		// Start each stage
		var wg sync.WaitGroup
		for i, stage := range p.stages {
			wg.Add(1)
			go func(stageIdx int, stageFn Stage, in, out chan interface{}) {
				defer wg.Done()
				defer close(out)
				
				for data := range in {
					select {
					case out <- stageFn(data):
					case <-p.done:
						return
					}
				}
			}(i, stage, channels[i], channels[i+1])
		}
		
		// Forward final output
		go func() {
			for result := range channels[len(channels)-1] {
				select {
				case p.output <- result:
				case <-p.done:
					return
				}
			}
		}()
		
		wg.Wait()
	}()
}

// Input returns the input channel
func (p *Pipeline) Input() chan<- interface{} {
	return p.input
}

// Output returns the output channel
func (p *Pipeline) Output() <-chan interface{} {
	return p.output
}

// Stop stops the pipeline
func (p *Pipeline) Stop() {
	close(p.done)
	close(p.input)
}

// RateLimiter implements a token bucket rate limiter
type RateLimiter struct {
	tokens    int64
	maxTokens int64
	refillRate int64
	lastRefill int64
	mu        sync.Mutex
}

// NewRateLimiter creates a new rate limiter
func NewRateLimiter(maxTokens, refillRate int64) *RateLimiter {
	return &RateLimiter{
		tokens:     maxTokens,
		maxTokens:  maxTokens,
		refillRate: refillRate,
		lastRefill: time.Now().UnixNano(),
	}
}

// Allow checks if an action is allowed
func (rl *RateLimiter) Allow() bool {
	rl.mu.Lock()
	defer rl.mu.Unlock()
	
	now := time.Now().UnixNano()
	elapsed := now - rl.lastRefill
	
	// Refill tokens based on elapsed time
	tokensToAdd := (elapsed / int64(time.Second)) * rl.refillRate
	rl.tokens = min(rl.maxTokens, rl.tokens + tokensToAdd)
	rl.lastRefill = now
	
	if rl.tokens > 0 {
		rl.tokens--
		return true
	}
	
	return false
}

// CircuitBreaker implements the circuit breaker pattern
type CircuitBreaker struct {
	maxFailures   int64
	resetTimeout  time.Duration
	failures      int64
	lastFailure   time.Time
	state         int32 // 0: closed, 1: open, 2: half-open
	mu            sync.RWMutex
}

const (
	StateClosed   = iota
	StateOpen
	StateHalfOpen
)

// NewCircuitBreaker creates a new circuit breaker
func NewCircuitBreaker(maxFailures int64, resetTimeout time.Duration) *CircuitBreaker {
	return &CircuitBreaker{
		maxFailures:  maxFailures,
		resetTimeout: resetTimeout,
		state:        StateClosed,
	}
}

// Call executes a function with circuit breaker protection
func (cb *CircuitBreaker) Call(fn func() error) error {
	if !cb.allowRequest() {
		return fmt.Errorf("circuit breaker is open")
	}
	
	err := fn()
	
	if err != nil {
		cb.recordFailure()
		return err
	}
	
	cb.recordSuccess()
	return nil
}

// allowRequest checks if a request should be allowed
func (cb *CircuitBreaker) allowRequest() bool {
	cb.mu.RLock()
	defer cb.mu.RUnlock()
	
	state := atomic.LoadInt32(&cb.state)
	
	switch state {
	case StateClosed:
		return true
	case StateOpen:
		if time.Since(cb.lastFailure) > cb.resetTimeout {
			if atomic.CompareAndSwapInt32(&cb.state, StateOpen, StateHalfOpen) {
				return true
			}
		}
		return false
	case StateHalfOpen:
		return true
	}
	
	return false
}

// recordFailure records a failure
func (cb *CircuitBreaker) recordFailure() {
	cb.mu.Lock()
	defer cb.mu.Unlock()
	
	cb.failures++
	cb.lastFailure = time.Now()
	
	if cb.failures >= cb.maxFailures {
		atomic.StoreInt32(&cb.state, StateOpen)
	}
}

// recordSuccess records a success
func (cb *CircuitBreaker) recordSuccess() {
	cb.mu.Lock()
	defer cb.mu.Unlock()
	
	cb.failures = 0
	atomic.StoreInt32(&cb.state, StateClosed)
}

// LockFreeQueue implements a lock-free queue using atomic operations
type LockFreeQueue struct {
	head unsafe.Pointer
	tail unsafe.Pointer
}

type queueNode struct {
	data interface{}
	next unsafe.Pointer
}

// NewLockFreeQueue creates a new lock-free queue
func NewLockFreeQueue() *LockFreeQueue {
	node := &queueNode{}
	queue := &LockFreeQueue{
		head: unsafe.Pointer(node),
		tail: unsafe.Pointer(node),
	}
	return queue
}

// Enqueue adds an item to the queue
func (q *LockFreeQueue) Enqueue(data interface{}) {
	newNode := &queueNode{data: data}
	
	for {
		tail := (*queueNode)(atomic.LoadPointer(&q.tail))
		next := (*queueNode)(atomic.LoadPointer(&tail.next))
		
		if tail == (*queueNode)(atomic.LoadPointer(&q.tail)) {
			if next == nil {
				if atomic.CompareAndSwapPointer(&tail.next, unsafe.Pointer(next), unsafe.Pointer(newNode)) {
					break
				}
			} else {
				atomic.CompareAndSwapPointer(&q.tail, unsafe.Pointer(tail), unsafe.Pointer(next))
			}
		}
	}
	
	atomic.CompareAndSwapPointer(&q.tail, unsafe.Pointer(tail), unsafe.Pointer(newNode))
}

// Dequeue removes an item from the queue
func (q *LockFreeQueue) Dequeue() (interface{}, bool) {
	for {
		head := (*queueNode)(atomic.LoadPointer(&q.head))
		tail := (*queueNode)(atomic.LoadPointer(&q.tail))
		next := (*queueNode)(atomic.LoadPointer(&head.next))
		
		if head == (*queueNode)(atomic.LoadPointer(&q.head)) {
			if head == tail {
				if next == nil {
					return nil, false // Queue is empty
				}
				atomic.CompareAndSwapPointer(&q.tail, unsafe.Pointer(tail), unsafe.Pointer(next))
			} else {
				if next == nil {
					continue
				}
				
				data := next.data
				if atomic.CompareAndSwapPointer(&q.head, unsafe.Pointer(head), unsafe.Pointer(next)) {
					return data, true
				}
			}
		}
	}
}

// Demonstration functions

// DemonstrateWorkerPool shows the worker pool in action
func DemonstrateWorkerPool() {
	fmt.Println("🏭 Worker Pool Demonstration")
	fmt.Println("=" * 30)
	
	// Create worker pool
	pool := NewWorkerPool(runtime.NumCPU(), 100)
	pool.Start()
	
	// Submit jobs
	numJobs := 20
	for i := 0; i < numJobs; i++ {
		job := Job{
			ID:       i,
			Data:     fmt.Sprintf("Task %d", i),
			Priority: rand.Intn(5),
			Timeout:  time.Duration(rand.Intn(500)+100) * time.Millisecond,
		}
		
		if err := pool.SubmitJob(job); err != nil {
			log.Printf("Failed to submit job %d: %v", i, err)
		}
	}
	
	// Collect results
	for i := 0; i < numJobs; i++ {
		result, ok := pool.GetResult()
		if !ok {
			break
		}
		
		if result.Error != nil {
			fmt.Printf("Job %d failed: %v\n", result.JobID, result.Error)
		} else {
			fmt.Printf("Job %d completed: %v\n", result.JobID, result.Data)
		}
	}
	
	pool.Stop()
}

// DemonstratePipeline shows pipeline processing
func DemonstratePipeline() {
	fmt.Println("\n🔄 Pipeline Demonstration")
	fmt.Println("=" * 30)
	
	// Create pipeline stages
	stage1 := func(data interface{}) interface{} {
		// Double the number
		if num, ok := data.(int); ok {
			time.Sleep(10 * time.Millisecond) // Simulate work
			return num * 2
		}
		return data
	}
	
	stage2 := func(data interface{}) interface{} {
		// Add 10
		if num, ok := data.(int); ok {
			time.Sleep(10 * time.Millisecond) // Simulate work
			return num + 10
		}
		return data
	}
	
	stage3 := func(data interface{}) interface{} {
		// Convert to string
		time.Sleep(10 * time.Millisecond) // Simulate work
		return fmt.Sprintf("Result: %v", data)
	}
	
	// Create and start pipeline
	pipeline := NewPipeline(10, stage1, stage2, stage3)
	pipeline.Start()
	
	// Send data through pipeline
	go func() {
		defer close(pipeline.Input())
		for i := 1; i <= 10; i++ {
			pipeline.Input() <- i
		}
	}()
	
	// Collect results
	for result := range pipeline.Output() {
		fmt.Printf("Pipeline result: %v\n", result)
	}
	
	pipeline.Stop()
}

// DemonstrateRateLimiter shows rate limiting
func DemonstrateRateLimiter() {
	fmt.Println("\n⏱️  Rate Limiter Demonstration")
	fmt.Println("=" * 30)
	
	// Create rate limiter (5 requests per second)
	limiter := NewRateLimiter(5, 5)
	
	// Simulate requests
	for i := 0; i < 15; i++ {
		if limiter.Allow() {
			fmt.Printf("Request %d: ✅ Allowed\n", i+1)
		} else {
			fmt.Printf("Request %d: ❌ Rate limited\n", i+1)
		}
		
		time.Sleep(100 * time.Millisecond)
	}
}

// DemonstrateCircuitBreaker shows circuit breaker pattern
func DemonstrateCircuitBreaker() {
	fmt.Println("\n🔌 Circuit Breaker Demonstration")
	fmt.Println("=" * 30)
	
	// Create circuit breaker (3 failures, 2 second reset)
	cb := NewCircuitBreaker(3, 2*time.Second)
	
	// Simulate service calls
	failingService := func() error {
		// Simulate 70% failure rate
		if rand.Float32() < 0.7 {
			return fmt.Errorf("service error")
		}
		return nil
	}
	
	for i := 0; i < 10; i++ {
		err := cb.Call(failingService)
		if err != nil {
			fmt.Printf("Call %d: ❌ %v\n", i+1, err)
		} else {
			fmt.Printf("Call %d: ✅ Success\n", i+1)
		}
		
		time.Sleep(300 * time.Millisecond)
	}
}

// Helper function
func min(a, b int64) int64 {
	if a < b {
		return a
	}
	return b
}

// Required import for unsafe operations
import "unsafe"