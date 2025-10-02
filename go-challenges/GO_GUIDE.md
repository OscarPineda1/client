# 🐹 Go Concurrency & Microservices - Guía Completa

Go fue diseñado por Google para resolver problemas de concurrencia y escalabilidad en sistemas distribuidos. Es el lenguaje del cloud computing moderno.

## 🎯 ¿Por qué Go domina el cloud computing?

- **Concurrency nativa**: Goroutines y channels
- **Performance**: Compilado, garbage collector eficiente
- **Simplicidad**: Sintaxis minimalista pero poderosa
- **Adopción cloud**: Docker, Kubernetes, Terraform
- **Salarios atractivos**: DevOps/Cloud Engineers $85k-130k+ USD

## 📚 Roadmap de Aprendizaje

### Nivel 1: Go Fundamentals (Semana 1)

#### Core Concepts

- [ ] **Types & Variables**
- [ ] **Functions & Methods**
- [ ] **Interfaces**
- [ ] **Error Handling**
- [ ] **Packages & Modules**

#### Primeros Ejercicios

```bash
# En go-challenges/
go run src/basics/hello_world.go
go run src/basics/interfaces_demo.go
go run src/basics/error_handling.go
```

### Nivel 2: Concurrency Mastery (Semana 2-3)

#### Goroutines & Channels

- [ ] **Goroutines básicas**
- [ ] **Channels & Select**
- [ ] **Buffered channels**
- [ ] **Channel patterns**
- [ ] **Context package**

#### Patrones Avanzados

- [ ] **Worker pools**
- [ ] **Fan-in/Fan-out**
- [ ] **Pipeline patterns**
- [ ] **Rate limiting**
- [ ] **Circuit breaker**

### Nivel 3: Web Services (Semana 3-4)

#### HTTP & REST APIs

- [ ] **net/http package**
- [ ] **JSON handling**
- [ ] **Middleware patterns**
- [ ] **Authentication/Authorization**
- [ ] **Testing HTTP services**

#### Advanced Networking

- [ ] **gRPC services**
- [ ] **WebSocket connections**
- [ ] **TCP/UDP servers**
- [ ] **Load balancing**

### Nivel 4: Microservices Architecture (Semana 4-5)

#### Distributed Systems

- [ ] **Service discovery**
- [ ] **Configuration management**
- [ ] **Monitoring & logging**
- [ ] **Distributed tracing**
- [ ] **Health checks**

#### Production Concerns

- [ ] **Docker containerization**
- [ ] **Kubernetes deployment**
- [ ] **CI/CD pipelines**
- [ ] **Performance optimization**

## 🔧 Estructura del Proyecto

```
go-challenges/
├── go.mod                      # Module definition
├── go.sum                      # Dependency checksums
├── cmd/                        # Application entry points
│   ├── server/                # HTTP server
│   ├── worker/                # Background worker
│   └── cli/                   # CLI tools
├── src/
│   ├── basics/                # Go fundamentals
│   ├── concurrency/           # Goroutines & channels
│   ├── networking/            # HTTP, gRPC, TCP
│   ├── microservices/         # Distributed systems
│   ├── algorithms/            # Efficient algorithms
│   └── patterns/              # Design patterns
├── internal/                  # Private packages
│   ├── auth/                  # Authentication
│   ├── database/              # Database layer
│   ├── middleware/            # HTTP middleware
│   └── monitoring/            # Metrics & logging
├── pkg/                       # Public packages
├── api/                       # API definitions (protobuf)
├── deployments/              # Docker, K8s manifests
└── tests/                    # Integration tests
```

## 🚀 Comandos Esenciales

### Development Workflow

```bash
# Inicializar módulo
go mod init github.com/username/go-challenges

# Gestión de dependencias
go mod tidy
go mod download
go get -u ./...

# Build y ejecución
go build -o bin/server ./cmd/server
go run ./cmd/server
go install ./cmd/...
```

### Testing & Quality

```bash
# Testing
go test ./...
go test -race ./...
go test -cover ./...
go test -bench=. ./...

# Code quality
go fmt ./...
go vet ./...
golangci-lint run
go mod verify
```

### Production Builds

```bash
# Cross compilation
GOOS=linux GOARCH=amd64 go build -o bin/server-linux ./cmd/server

# Optimized builds
go build -ldflags="-s -w" -o bin/server ./cmd/server

# Static linking
CGO_ENABLED=0 go build -a -ldflags '-extldflags "-static"' ./cmd/server
```

## 🧪 Laboratorios Prácticos

### Lab 1: Concurrency Patterns

```go
// Worker Pool Pattern
package main

import (
    "fmt"
    "sync"
    "time"
)

type Job struct {
    ID     int
    Data   string
    Result chan string
}

type Worker struct {
    ID         int
    JobQueue   chan Job
    QuitSignal chan bool
}

func (w *Worker) Start() {
    go func() {
        for {
            select {
            case job := <-w.JobQueue:
                // Simulate work
                time.Sleep(time.Millisecond * 100)
                job.Result <- fmt.Sprintf("Worker %d processed job %d: %s",
                    w.ID, job.ID, job.Data)
            case <-w.QuitSignal:
                fmt.Printf("Worker %d stopping\n", w.ID)
                return
            }
        }
    }()
}

type WorkerPool struct {
    Workers    []*Worker
    JobQueue   chan Job
    NumWorkers int
}

func NewWorkerPool(numWorkers int) *WorkerPool {
    jobQueue := make(chan Job, 100)
    workers := make([]*Worker, numWorkers)

    for i := 0; i < numWorkers; i++ {
        workers[i] = &Worker{
            ID:         i + 1,
            JobQueue:   jobQueue,
            QuitSignal: make(chan bool),
        }
    }

    return &WorkerPool{
        Workers:    workers,
        JobQueue:   jobQueue,
        NumWorkers: numWorkers,
    }
}

func (wp *WorkerPool) Start() {
    for _, worker := range wp.Workers {
        worker.Start()
    }
}

func (wp *WorkerPool) Submit(job Job) {
    wp.JobQueue <- job
}

func (wp *WorkerPool) Stop() {
    for _, worker := range wp.Workers {
        worker.QuitSignal <- true
    }
}
```

### Lab 2: HTTP Microservice

```go
// RESTful API with middleware
package main

import (
    "context"
    "encoding/json"
    "fmt"
    "log"
    "net/http"
    "time"

    "github.com/gorilla/mux"
)

type User struct {
    ID    int    `json:"id"`
    Name  string `json:"name"`
    Email string `json:"email"`
}

type UserService struct {
    users map[int]*User
    mu    sync.RWMutex
}

func NewUserService() *UserService {
    return &UserService{
        users: make(map[int]*User),
    }
}

func (us *UserService) GetUser(id int) (*User, error) {
    us.mu.RLock()
    defer us.mu.RUnlock()

    user, exists := us.users[id]
    if !exists {
        return nil, fmt.Errorf("user %d not found", id)
    }
    return user, nil
}

func (us *UserService) CreateUser(user *User) error {
    us.mu.Lock()
    defer us.mu.Unlock()

    us.users[user.ID] = user
    return nil
}

// Middleware
func LoggingMiddleware(next http.Handler) http.Handler {
    return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
        start := time.Now()
        next.ServeHTTP(w, r)
        log.Printf("%s %s %v", r.Method, r.URL.Path, time.Since(start))
    })
}

func AuthMiddleware(next http.Handler) http.Handler {
    return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
        token := r.Header.Get("Authorization")
        if token == "" {
            http.Error(w, "Unauthorized", http.StatusUnauthorized)
            return
        }
        // Validate token logic here
        next.ServeHTTP(w, r)
    })
}

// Handlers
func (us *UserService) getUserHandler(w http.ResponseWriter, r *http.Request) {
    vars := mux.Vars(r)
    id := vars["id"]

    // Convert string to int and get user
    // Implementation here

    w.Header().Set("Content-Type", "application/json")
    json.NewEncoder(w).Encode(user)
}

func (us *UserService) createUserHandler(w http.ResponseWriter, r *http.Request) {
    var user User
    if err := json.NewDecoder(r.Body).Decode(&user); err != nil {
        http.Error(w, err.Error(), http.StatusBadRequest)
        return
    }

    if err := us.CreateUser(&user); err != nil {
        http.Error(w, err.Error(), http.StatusInternalServerError)
        return
    }

    w.Header().Set("Content-Type", "application/json")
    w.WriteHeader(http.StatusCreated)
    json.NewEncoder(w).Encode(user)
}

func main() {
    userService := NewUserService()

    r := mux.NewRouter()

    // Apply middleware
    r.Use(LoggingMiddleware)

    // Routes
    api := r.PathPrefix("/api/v1").Subrouter()
    api.Use(AuthMiddleware)

    api.HandleFunc("/users/{id}", userService.getUserHandler).Methods("GET")
    api.HandleFunc("/users", userService.createUserHandler).Methods("POST")

    server := &http.Server{
        Addr:           ":8080",
        Handler:        r,
        ReadTimeout:    15 * time.Second,
        WriteTimeout:   15 * time.Second,
        IdleTimeout:    60 * time.Second,
    }

    log.Println("Server starting on :8080")
    log.Fatal(server.ListenAndServe())
}
```

### Lab 3: gRPC Microservice

```go
// gRPC service definition
syntax = "proto3";

package user;

option go_package = "./proto/user";

service UserService {
    rpc GetUser(GetUserRequest) returns (GetUserResponse);
    rpc CreateUser(CreateUserRequest) returns (CreateUserResponse);
    rpc ListUsers(ListUsersRequest) returns (stream ListUsersResponse);
}

message User {
    int64 id = 1;
    string name = 2;
    string email = 3;
    string created_at = 4;
}

message GetUserRequest {
    int64 id = 1;
}

message GetUserResponse {
    User user = 1;
}

// Server implementation
package main

import (
    "context"
    "log"
    "net"

    "google.golang.org/grpc"
    pb "your-module/proto/user"
)

type userServer struct {
    pb.UnimplementedUserServiceServer
    users map[int64]*pb.User
}

func (s *userServer) GetUser(ctx context.Context, req *pb.GetUserRequest) (*pb.GetUserResponse, error) {
    user, exists := s.users[req.Id]
    if !exists {
        return nil, status.Errorf(codes.NotFound, "user %d not found", req.Id)
    }

    return &pb.GetUserResponse{User: user}, nil
}

func main() {
    lis, err := net.Listen("tcp", ":50051")
    if err != nil {
        log.Fatalf("failed to listen: %v", err)
    }

    s := grpc.NewServer()
    pb.RegisterUserServiceServer(s, &userServer{
        users: make(map[int64]*pb.User),
    })

    log.Println("gRPC server listening on :50051")
    if err := s.Serve(lis); err != nil {
        log.Fatalf("failed to serve: %v", err)
    }
}
```

## 📈 Proyectos por Complejidad

### 🟢 Principiante

#### CLI Tool

- [ ] **Command parsing** (cobra)
- [ ] **File operations**
- [ ] **Configuration** (viper)
- [ ] **Testing**

#### Simple Web Server

- [ ] **HTTP handlers**
- [ ] **JSON APIs**
- [ ] **Middleware**
- [ ] **Static file serving**

### 🟡 Intermedio

#### Chat Server

- [ ] **WebSocket connections**
- [ ] **Real-time messaging**
- [ ] **User authentication**
- [ ] **Message persistence**

#### URL Shortener

- [ ] **Database integration**
- [ ] **Caching (Redis)**
- [ ] **Rate limiting**
- [ ] **Analytics**

### 🔴 Avanzado

#### Distributed Task Queue

- [ ] **Message broker** (RabbitMQ/Kafka)
- [ ] **Worker orchestration**
- [ ] **Job persistence**
- [ ] **Monitoring dashboard**

#### API Gateway

- [ ] **Route management**
- [ ] **Load balancing**
- [ ] **Circuit breaker**
- [ ] **Request/Response transformation**

### ⚫ Expert Level

#### Container Orchestrator

- [ ] **Pod scheduling**
- [ ] **Service discovery**
- [ ] **Health monitoring**
- [ ] **Auto-scaling**
- [ ] **Network management**

## 🛠️ Ecosystem & Libraries

### Standard Library

- **net/http** - HTTP client/server
- **context** - Request contexts
- **sync** - Synchronization primitives
- **database/sql** - Database interface
- **encoding/json** - JSON processing

### Web Frameworks

- **Gin** - Fast HTTP framework
- **Echo** - High performance framework
- **Fiber** - Express-inspired framework
- **Buffalo** - Full-stack framework

### Database

- **GORM** - ORM library
- **sqlx** - SQL extensions
- **go-redis** - Redis client
- **mongo-driver** - MongoDB driver

### Microservices

- **gRPC** - RPC framework
- **go-kit** - Microservice toolkit
- **Consul** - Service discovery
- **Prometheus** - Monitoring

### Testing

- **testify** - Testing toolkit
- **gomock** - Mock generation
- **httptest** - HTTP testing
- **go-sqlmock** - SQL mocking

## 📊 Performance Benchmarks

### Concurrency Performance

- [ ] **Goroutines**: > 100k concurrent
- [ ] **Channel ops**: > 1M ops/sec
- [ ] **Memory**: < 2KB per goroutine
- [ ] **Context switching**: < 1μs

### HTTP Performance

- [ ] **Requests/sec**: > 50k req/sec
- [ ] **Response time**: < 1ms (p95)
- [ ] **Memory usage**: < 100MB
- [ ] **CPU usage**: < 50%

## 🎖️ Milestones de Progreso

### 🥉 Go Beginner

- [ ] Syntax básica dominada
- [ ] 5 programas CLI funcionales
- [ ] HTTP server básico
- [ ] Tests unitarios

### 🥈 Go Developer

- [ ] Concurrency patterns aplicados
- [ ] gRPC service implementado
- [ ] Database integration
- [ ] Docker containerization

### 🥇 Go Expert

- [ ] Microservices architecture
- [ ] Production deployment
- [ ] Performance optimization
- [ ] Open source contribution

## 💡 Best Practices

### Concurrency Patterns

```go
// ✅ Good: Use channels for communication
func worker(jobs <-chan Job, results chan<- Result) {
    for job := range jobs {
        results <- process(job)
    }
}

// ✅ Good: Context for cancellation
func processWithContext(ctx context.Context, data string) error {
    select {
    case <-ctx.Done():
        return ctx.Err()
    default:
        // Process data
        return nil
    }
}

// ✅ Good: Sync.WaitGroup for coordination
var wg sync.WaitGroup
for i := 0; i < numWorkers; i++ {
    wg.Add(1)
    go func() {
        defer wg.Done()
        worker()
    }()
}
wg.Wait()
```

### Error Handling

```go
// ✅ Good: Explicit error handling
result, err := riskyOperation()
if err != nil {
    return fmt.Errorf("failed to perform operation: %w", err)
}

// ✅ Good: Custom error types
type ValidationError struct {
    Field string
    Message string
}

func (e ValidationError) Error() string {
    return fmt.Sprintf("validation failed for %s: %s", e.Field, e.Message)
}
```

### API Design

```go
// ✅ Good: Interface segregation
type Reader interface {
    Read([]byte) (int, error)
}

type Writer interface {
    Write([]byte) (int, error)
}

// ✅ Good: Accept interfaces, return structs
func ProcessData(r Reader) (*Result, error) {
    // Implementation
}
```

## 📚 Recursos de Estudio

### Documentación Oficial

- **Go Tour** - Interactive tutorial
- **Effective Go** - Best practices
- **Go Blog** - Official blog
- **Package Documentation** - pkg.go.dev

### Libros Recomendados

1. **"The Go Programming Language"** - Donovan & Kernighan
2. **"Concurrency in Go"** - Katherine Cox-Buday
3. **"Go in Action"** - William Kennedy
4. **"Building Microservices with Go"** - Nic Jackson

### Comunidades

- **r/golang** - Reddit community
- **Gophers Slack** - Active community
- **Go Time Podcast** - Weekly podcast
- **GopherCon** - Annual conference

## 🎯 Proyecto Capstone: Distributed Message Queue

```go
// Sistema completo de colas distribuidas
type MessageQueue struct {
    brokers    []Broker
    partitions map[string][]Partition
    consumers  map[string][]Consumer
    producers  map[string][]Producer
}

type Message struct {
    ID        string
    Topic     string
    Partition int
    Key       string
    Value     []byte
    Timestamp time.Time
}

// Implementar:
// - Partitioning strategy
// - Replication
// - Consumer groups
// - Exactly-once delivery
// - Monitoring & metrics
```

---

Go te convierte en un arquitecto de sistemas distribuidos. ¡Simplicity is the ultimate sophistication! 🐹⚡✨
