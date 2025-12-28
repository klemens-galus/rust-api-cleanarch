                                                                                                                                                                                                                                                               # Animal Facts API - Complete Application Guide

This document provides a comprehensive explanation of how the Animal Facts API application works, its architecture, and all its components.

## Table of Contents
1. [Overview](#overview)
2. [Application Architecture](#application-architecture)
3. [Project Structure](#project-structure)
4. [Application Startup](#application-startup)
5. [API Endpoints](#api-endpoints)
6. [Data Flow Examples](#data-flow-examples)
7. [Database Layer](#database-layer)
8. [HTTP Client Layer](#http-client-layer)
9. [Configuration](#configuration)
10. [Testing Strategy](#testing-strategy)
11. [Key Design Patterns](#key-design-patterns)

## Overview

The **Animal Facts API** is a RESTful web service built with Rust that provides facts about dogs and cats. It demonstrates Clean Architecture principles with clear separation of concerns.

### Features
- **Dog Facts**: Stored in PostgreSQL database
  - GET all dog facts
  - GET dog fact by ID
  - POST create new dog fact
- **Cat Facts**: Fetched from external HTTP API
  - GET all cat facts
  - GET random cat fact

### Technology Stack
- **Web Framework**: Actix-web 4
- **Database**: PostgreSQL with Diesel ORM
- **HTTP Client**: Reqwest
- **Async Runtime**: Tokio
- **Testing**: Mockall for mocking

## Application Architecture

The application follows **Clean Architecture** with three main layers:

```
┌─────────────────────────────────────────────────────────────┐
│                    ADAPTERS LAYER                           │
│  ┌──────────────────┐         ┌──────────────────┐         │
│  │   API Adapters   │         │   SPI Adapters   │         │
│  │  (HTTP/Web)      │         │  (DB/HTTP Client)│         │
│  │                  │         │                  │         │
│  │ • Controllers    │         │ • Repositories    │         │
│  │ • Mappers        │         │ • Models          │         │
│  │ • Payloads       │         │ • Connections     │         │
│  │ • Presenters      │         │                  │         │
│  └──────────────────┘         └──────────────────┘         │
└─────────────────────────────────────────────────────────────┘
                            ↕
┌─────────────────────────────────────────────────────────────┐
│                  APPLICATION LAYER                          │
│  ┌──────────────────┐         ┌──────────────────┐         │
│  │    Use Cases     │         │   Repositories    │         │
│  │                  │         │    (Abstracts)     │         │
│  │ • Business Logic │         │ • Interfaces      │         │
│  │ • Orchestration  │         │ • Contracts       │         │
│  └──────────────────┘         └──────────────────┘         │
└─────────────────────────────────────────────────────────────┘
                            ↕
┌─────────────────────────────────────────────────────────────┐
│                     DOMAIN LAYER                            │
│  ┌──────────────────┐         ┌──────────────────┐         │
│  │     Entities     │         │      Errors      │         │
│  │                  │         │                  │         │
│  │ • DogFactEntity  │         │ • ApiError       │         │
│  │ • CatFactEntity  │         │                  │         │
│  └──────────────────┘         └──────────────────┘         │
└─────────────────────────────────────────────────────────────┘
```

### Layer Responsibilities

1. **Domain Layer** (Inner Core)
   - Pure business entities
   - No framework dependencies
   - Business rules and logic

2. **Application Layer** (Use Cases)
   - Orchestrates business logic
   - Defines repository interfaces (abstractions)
   - Independent of frameworks

3. **Adapters Layer** (Outer Shell)
   - **API Adapters**: HTTP controllers, request/response handling
   - **SPI Adapters**: Database and HTTP client implementations
   - Framework-specific code

## Project Structure

```
src/
├── main.rs                    # Application entry point
├── lib.rs                     # Library root
│
├── domain/                    # Domain Layer
│   ├── dog_fact_entity.rs    # Dog fact business entity
│   ├── cat_fact_entity.rs    # Cat fact business entity
│   └── error.rs               # Domain errors
│
├── application/              # Application Layer
│   ├── usecases/             # Business use cases
│   │   ├── get_all_dog_facts_usecase.rs
│   │   ├── get_one_dog_fact_by_id_usecase.rs
│   │   ├── create_dog_fact_usecase.rs
│   │   ├── get_all_cat_facts_usecase.rs
│   │   └── get_one_random_cat_fact_usecase.rs
│   ├── repositories/        # Repository interfaces (traits)
│   │   ├── dog_facts_repository_abstract.rs
│   │   └── cat_facts_repository_abstract.rs
│   ├── mappers/              # Data transformation interfaces
│   │   ├── api_mapper.rs
│   │   ├── db_mapper.rs
│   │   └── http_mapper.rs
│   └── utils/               # Application utilities
│       └── error_handling_utils.rs
│
├── adapters/                 # Adapters Layer
│   ├── api/                  # HTTP API Adapters
│   │   ├── dog_facts/
│   │   │   ├── dog_facts_controllers.rs
│   │   │   ├── dog_facts_mappers.rs
│   │   │   ├── dog_facts_payloads.rs
│   │   │   └── dog_facts_presenters.rs
│   │   ├── cat_facts/
│   │   │   ├── cat_facts_controllers.rs
│   │   │   ├── cat_facts_mappers.rs
│   │   │   ├── cat_facts_payloads.rs
│   │   │   └── cat_facts_presenters.rs
│   │   └── shared/
│   │       ├── routes.rs
│   │       ├── app_state.rs
│   │       └── error_presenter.rs
│   │
│   └── spi/                  # External System Adapters
│       ├── db/              # Database Adapter
│       │   ├── db_dog_facts_repository.rs
│       │   ├── db_connection.rs
│       │   ├── db_mappers.rs
│       │   ├── models.rs
│       │   └── schema.rs
│       └── http/            # HTTP Client Adapter
│           ├── http_cat_facts_repository.rs
│           ├── http_connection.rs
│           ├── http_mappers.rs
│           └── http_models.rs
│
└── infrastructure/          # Infrastructure setup
    └── mod.rs               # Server configuration
```

## Application Startup

### 1. Entry Point (`main.rs`)

```rust
#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // 1. Determine environment file (.env, .env.dev, .env.test)
    let environment_file = if let Ok(e) = env::var("ENV") {
        format!(".env.{}", e)
    } else {
        String::from(".env")
    };
    
    // 2. Load environment variables
    dotenv::from_filename(environment_file).ok();
    
    // 3. Bind to port 8888
    let listener = TcpListener::bind("0.0.0.0:8888")?;
    
    // 4. Get database name from environment
    let database_name = dotenv::var("DATABASE_NAME").expect("DATABASE_NAME must be set");
    
    // 5. Start the server
    run(listener, &database_name)?.await
}
```

### 2. Server Setup (`infrastructure/mod.rs`)

```rust
pub fn server(listener: TcpListener, db_name: &str) -> Result<Server, std::io::Error> {
    // 1. Setup logging
    env::set_var("RUST_BACKTRACE", "1");
    env::set_var("RUST_LOG", "actix_web=debug");
    env_logger::try_init();
    
    // 2. Initialize database connection
    let db_connection = DbConnection { db_name: db_name.to_string() };
    
    // 3. Initialize HTTP client connection
    let http_connection = HttpConnection {};
    
    // 4. Create application state with repositories
    let data = web::Data::new(AppState {
        app_name: String::from("Animal Facts API"),
        cats_repository: CatFactsRepository {
            http_connection,
            source: dotenv::var("CATS_SOURCE").expect("CATS_SOURCE must be set"),
        },
        dogs_repository: DogFactsRepository { db_connection },
    });
    
    // 5. Configure and start HTTP server
    HttpServer::new(move || {
        App::new()
            .app_data(data.clone())
            .wrap(Logger::default())
            .configure(adapters::api::shared::routes::routes)
    })
    .listen(listener)?
    .run()
}
```

### 3. Route Configuration (`adapters/api/shared/routes.rs`)

```rust
pub fn routes(config: &mut web::ServiceConfig) {
    config
        .service(web::scope("/api/v1/dogs").configure(dog_facts_controllers::routes))
        .service(web::scope("/api/v1/cats").configure(cat_facts_controllers::routes));
}
```

## API Endpoints

### Dog Facts Endpoints

#### 1. GET All Dog Facts
- **Endpoint**: `GET /api/v1/dogs/`
- **Description**: Retrieves all dog facts from the database
- **Response**: Array of dog facts
```json
[
  {
    "fact_id": 1,
    "txt": "Forty-five percent of U.S. dogs sleep in their owner's bed"
  },
  {
    "fact_id": 2,
    "txt": "Seventy percent of people sign their dog's name on their holiday cards"
  }
]
```

**Flow**:
```
HTTP Request
  → dog_facts_controllers::get_all_dog_facts
    → GetAllDogFactsUseCase
      → DogFactsRepositoryAbstract::get_all_dog_facts
        → DogFactsRepository (DB)
          → PostgreSQL SELECT query
            → Returns entities
              → Mapped to presenters
                → JSON response
```

#### 2. GET Dog Fact by ID
- **Endpoint**: `GET /api/v1/dogs/{fact_id}`
- **Description**: Retrieves a specific dog fact by its ID
- **Response**: Single dog fact
```json
{
  "fact_id": 1,
  "txt": "Forty-five percent of U.S. dogs sleep in their owner's bed"
}
```

#### 3. POST Create Dog Fact
- **Endpoint**: `POST /api/v1/dogs/fact`
- **Description**: Creates a new dog fact in the database
- **Request Body**:
```json
{
  "fact": "Dogs have three eyelids, including one to keep their eyes moist and protected."
}
```
- **Response**: `201 Created` with the created dog fact
```json
{
  "fact_id": 4,
  "txt": "Dogs have three eyelids, including one to keep their eyes moist and protected."
}
```

### Cat Facts Endpoints

#### 1. GET All Cat Facts
- **Endpoint**: `GET /api/v1/cats/`
- **Description**: Fetches all cat facts from external API
- **Response**: Array of cat facts
```json
[
  {
    "fact_txt": "Cats have 32 muscles in each ear.",
    "fact_length": 32
  }
]
```

**Flow**:
```
HTTP Request
  → cat_facts_controllers::get_all_cat_facts
    → GetAllCatFactsUseCase
      → CatFactsRepositoryAbstract::get_all_cat_facts
        → CatFactsRepository (HTTP Client)
          → External API GET request
            → Returns entities
              → Mapped to presenters
                → JSON response
```

#### 2. GET Random Cat Fact
- **Endpoint**: `GET /api/v1/cats/random`
- **Description**: Fetches a random cat fact from external API
- **Response**: Single cat fact
```json
{
  "fact_txt": "A cat's purr may be a form of self-healing.",
  "fact_length": 42
}
```

## Data Flow Examples

### Example 1: Creating a Dog Fact (POST)

```
1. Client Request
   POST /api/v1/dogs/fact
   Body: {"fact": "Dogs can smell disease"}

2. Routes
   → Matches /api/v1/dogs scope
   → Routes to dog_facts_controllers::create_dog_fact

3. Controller
   → Receives: DogFactPayload { fact: "Dogs can smell disease" }
   → Maps to: DogFactEntity { fact_id: 0, fact: "Dogs can smell disease" }
   → Creates: CreateDogFactUseCase

4. Use Case
   → Calls: repository.create_dog_fact("Dogs can smell disease")
   → Handles errors

5. Repository (Database)
   → Creates: NewDogFact { fact: "Dogs can smell disease" }
   → SQL: INSERT INTO dog_facts (fact) VALUES ('Dogs can smell disease')
   → Returns: DogFact { id: 5, fact: "Dogs can smell disease" }
   → Maps to: DogFactEntity { fact_id: 5, fact: "Dogs can smell disease" }

6. Response
   → Maps to: DogFactPresenter { fact_id: 5, txt: "Dogs can smell disease" }
   → HTTP 201 Created
   → JSON: {"fact_id": 5, "txt": "Dogs can smell disease"}
```

### Example 2: Getting All Dog Facts (GET)

```
1. Client Request
   GET /api/v1/dogs/

2. Routes
   → Matches /api/v1/dogs scope
   → Routes to dog_facts_controllers::get_all_dog_facts

3. Controller
   → Creates: GetAllDogFactsUseCase

4. Use Case
   → Calls: repository.get_all_dog_facts()

5. Repository (Database)
   → SQL: SELECT * FROM dog_facts
   → Returns: [DogFact { id: 1, fact: "..." }, ...]
   → Maps to: [DogFactEntity { fact_id: 1, fact: "..." }, ...]

6. Response
   → Maps each to: [DogFactPresenter { fact_id: 1, txt: "..." }, ...]
   → HTTP 200 OK
   → JSON: [{"fact_id": 1, "txt": "..."}, ...]
```

### Example 3: Getting Random Cat Fact (GET)

```
1. Client Request
   GET /api/v1/cats/random

2. Routes
   → Matches /api/v1/cats scope
   → Routes to cat_facts_controllers::get_one_random_cat_fact

3. Controller
   → Creates: GetOneRandomCatFactUseCase

4. Use Case
   → Calls: repository.get_random_cat_fact()

5. Repository (HTTP Client)
   → HTTP GET: {CATS_SOURCE}/fact
   → External API returns: {"fact": "Cats sleep 12-16 hours per day"}
   → Maps to: CatFactEntity { fact_txt: "...", fact_length: 35 }

6. Response
   → Maps to: CatFactPresenter { fact_txt: "...", fact_length: 35 }
   → HTTP 200 OK
   → JSON: {"fact_txt": "...", "fact_length": 35}
```

## Database Layer

### Database Connection (`db_connection.rs`)

```rust
pub struct DbConnection {
    pub db_name: String,
}

impl DbConnection {
    pub fn get_pool(&self) -> DbPool {
        let database_url = dotenv::var("DATABASE_URL").expect("DATABASE_URL must be set");
        let database = format!("{}/{}", database_url, &self.db_name);
        
        let manager = ConnectionManager::<PgConnection>::new(&database);
        r2d2::Pool::new(manager).unwrap()
    }
}
```

- Uses **R2D2** connection pooling
- Connects to PostgreSQL via Diesel ORM
- Database URL and name from environment variables

### Database Schema

```sql
CREATE TABLE "dog_facts" (
  id SERIAL PRIMARY KEY,
  fact VARCHAR NOT NULL
);
```

### Repository Implementation

The `DogFactsRepository` implements the `DogFactsRepositoryAbstract` trait:

- **get_all_dog_facts()**: SELECT all records
- **get_dog_fact_by_id()**: SELECT by ID
- **create_dog_fact()**: INSERT new record, returns created entity with ID

## HTTP Client Layer

### HTTP Connection (`http_connection.rs`)

```rust
pub struct HttpConnection {}

impl HttpConnection {
    pub fn client(&self) -> reqwest::Client {
        reqwest::Client::new()
    }
}
```

- Uses **Reqwest** HTTP client
- Creates a new client instance for each request

### Repository Implementation

The `CatFactsRepository` implements the `CatFactsRepositoryAbstract` trait:

- **get_all_cat_facts()**: GET `{CATS_SOURCE}/facts`
- **get_random_cat_fact()**: GET `{CATS_SOURCE}/fact`

The external API source is configured via `CATS_SOURCE` environment variable.

## Configuration

### Environment Variables

The application uses environment-specific configuration files:

- `.env` - Default configuration
- `.env.dev` - Development configuration (when `ENV=dev`)
- `.env.test` - Test configuration (when `ENV=test`)

**Required Variables**:
```bash
DATABASE_URL=postgresql://postgres:postgres@localhost
DATABASE_NAME=animal_fact_db
CATS_SOURCE=http://localhost:3000/api  # External cat facts API
```

### Running the Application

```bash
# Development
ENV=dev cargo run

# Production
ENV=prod cargo run

# Test
ENV=test cargo test
```

The server runs on **port 8888** by default.

## Testing Strategy

### Unit Tests

Each use case has unit tests using **Mockall** to mock repository dependencies:

```rust
#[actix_rt::test]
async fn test_should_return_list() {
    let mut dog_fact_repository = MockDogFactsRepositoryAbstract::new();
    dog_fact_repository
        .expect_get_all_dog_facts()
        .times(1)
        .returning(|| Ok(vec![...]));
    
    let usecase = GetAllDogFactsUseCase::new(&dog_fact_repository);
    let data = usecase.execute().await.unwrap();
    
    assert_eq!(data.len(), 2);
}
```

### Integration Tests

Integration tests (`tests/integration_tests/`):

1. **Database Tests**: Create isolated test databases with fixtures
2. **HTTP Tests**: Spin up test API server with mock data
3. **End-to-End Tests**: Test complete request/response cycles

**Test Database Setup**:
- Each test creates a new database
- Loads JSON fixtures from `tests/integration_tests/fixtures/`
- Cleans up after test completion

## Key Design Patterns

### 1. Dependency Inversion Principle

The application layer depends on **abstractions** (traits), not concrete implementations:

```rust
// Application layer defines the interface
trait DogFactsRepositoryAbstract {
    async fn get_all_dog_facts(&self) -> Result<Vec<DogFactEntity>, Box<dyn Error>>;
}

// Adapter layer implements it
impl DogFactsRepositoryAbstract for DogFactsRepository { ... }
```

### 2. Use Case Pattern

Each business operation is encapsulated in a use case:

```rust
pub struct GetAllDogFactsUseCase<'a> {
    repository: &'a dyn DogFactsRepositoryAbstract,
}

impl AbstractUseCase<Vec<DogFactEntity>> for GetAllDogFactsUseCase {
    async fn execute(&self) -> Result<Vec<DogFactEntity>, ApiError> { ... }
}
```

### 3. Mapper Pattern

Data transformation between layers is handled by mappers:

- **API Mapper**: Domain Entity ↔ API Payload/Presenter
- **DB Mapper**: Domain Entity ↔ Database Model
- **HTTP Mapper**: Domain Entity ↔ HTTP API Model

### 4. Repository Pattern

Data access is abstracted through repository interfaces:

- Application layer uses repository traits
- Adapter layer provides implementations
- Easy to swap implementations (e.g., database → file system)

### 5. Error Handling

Errors flow through layers and are transformed appropriately:

```
Database Error
  → Repository Error (Box<dyn Error>)
    → Use Case Error (ApiError)
      → Controller Error (ErrorReponse)
        → HTTP Error Response
```

## Benefits of This Architecture

1. **Testability**: Each layer can be tested independently with mocks
2. **Maintainability**: Clear boundaries make code easy to understand
3. **Flexibility**: Can swap implementations without changing business logic
4. **Scalability**: Easy to add new features following the same pattern
5. **Independence**: Business logic is independent of frameworks
6. **Separation of Concerns**: Each layer has a single responsibility

## Adding New Features

To add a new feature (e.g., update dog fact):

1. **Domain**: Add/update entity if needed
2. **Application**: 
   - Add use case (`update_dog_fact_usecase.rs`)
   - Add method to repository abstract trait
3. **Adapters**:
   - Add method to repository implementation
   - Add controller endpoint
   - Add/update payloads and presenters
   - Update routes

This maintains consistency with the existing architecture.

