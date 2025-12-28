# POST Dog Fact Endpoint - Architecture Explanation

This document explains how the POST endpoint for creating dog facts works in this clean architecture Rust application.

## Table of Contents
1. [Overview](#overview)
2. [Clean Architecture Layers](#clean-architecture-layers)
3. [Request Flow](#request-flow)
4. [Layer-by-Layer Breakdown](#layer-by-layer-breakdown)
5. [Data Transformation](#data-transformation)
6. [Complete Example](#complete-example)

## Overview

The POST endpoint allows creating new dog facts in the database. The endpoint is:
- **URL**: `POST /api/v1/dogs/fact`
- **Request Body**: `{"fact": "Your dog fact text here"}`
- **Response**: `201 Created` with the created dog fact including auto-generated ID

## Clean Architecture Layers

This application follows Clean Architecture principles with clear separation of concerns:

```
┌─────────────────────────────────────────────────────────┐
│                    Adapters Layer                         │
│  ┌──────────────┐              ┌──────────────┐          │
│  │   API (HTTP) │              │   SPI (DB)   │          │
│  │  Controllers │              │  Repository  │          │
│  │  Mappers     │              │  Models      │          │
│  │  Payloads    │              │  Schema      │          │
│  │  Presenters  │              │              │          │
│  └──────────────┘              └──────────────┘          │
└─────────────────────────────────────────────────────────┘
                            ↕
┌─────────────────────────────────────────────────────────┐
│                  Application Layer                        │
│  ┌──────────────┐              ┌──────────────┐          │
│  │  Use Cases   │              │  Repository  │          │
│  │  Interfaces  │              │  Abstracts   │          │
│  │  Mappers     │              │              │          │
│  └──────────────┘              └──────────────┘          │
└─────────────────────────────────────────────────────────┘
                            ↕
┌─────────────────────────────────────────────────────────┐
│                    Domain Layer                          │
│  ┌──────────────┐              ┌──────────────┐          │
│  │   Entities   │              │    Errors    │          │
│  │  Business    │              │              │          │
│  │   Logic      │              │              │          │
│  └──────────────┘              └──────────────┘          │
└─────────────────────────────────────────────────────────┘
```

## Request Flow

Here's the complete flow when a POST request is made:

```
1. HTTP Request
   ↓
2. Routes Configuration (routes.rs)
   ↓
3. Controller (dog_facts_controllers.rs)
   ├─→ Receives JSON payload
   ├─→ Maps payload to entity (via Mapper)
   └─→ Calls Use Case
       ↓
4. Use Case (create_dog_fact_usecase.rs)
   ├─→ Business logic validation
   └─→ Calls Repository Abstract
       ↓
5. Repository Abstract (dog_facts_repository_abstract.rs)
   └─→ Interface definition (trait)
       ↓
6. Repository Implementation (db_dog_facts_repository.rs)
   ├─→ Maps entity to DB model
   ├─→ Executes SQL insert via Diesel ORM
   └─→ Returns created entity with ID
       ↓
7. Response flows back through layers
   ├─→ Entity → Presenter (via Mapper)
   └─→ JSON response with 201 Created
```

## Layer-by-Layer Breakdown

### 1. Adapters Layer - API (HTTP)

#### Routes (`src/adapters/api/shared/routes.rs`)
```rust
pub fn routes(config: &mut web::ServiceConfig) {
    config
        .service(web::scope("/api/v1/dogs").configure(dog_facts_controllers::routes))
        // ...
}
```
- **Responsibility**: Route configuration
- **What it does**: Maps `/api/v1/dogs` scope to dog facts controllers

#### Controller (`src/adapters/api/dog_facts/dog_facts_controllers.rs`)
```rust
#[post("/fact")]
async fn create_dog_fact(
    data: web::Data<AppState>, 
    payload: web::Json<DogFactPayload>
) -> Result<HttpResponse, ErrorReponse>
```
- **Responsibility**: HTTP request handling
- **What it does**:
  1. Receives JSON payload from HTTP request
  2. Extracts `AppState` (contains repository instances)
  3. Converts payload to entity using mapper
  4. Creates and executes use case
  5. Maps result to presenter
  6. Returns HTTP 201 Created response

#### Payload (`src/adapters/api/dog_facts/dog_facts_payloads.rs`)
```rust
#[derive(Serialize, Deserialize, Debug)]
pub struct DogFactPayload {
    pub fact: String,
}
```
- **Responsibility**: HTTP request/response data structure
- **What it does**: Defines the JSON structure expected from the client

#### Presenter (`src/adapters/api/dog_facts/dog_facts_presenters.rs`)
```rust
#[derive(Serialize, Deserialize, Debug)]
pub struct DogFactPresenter {
    pub fact_id: i32,
    pub txt: String,
}
```
- **Responsibility**: HTTP response data structure
- **What it does**: Defines the JSON structure returned to the client
- **Note**: Uses `txt` instead of `fact` for the API response

#### Mapper (`src/adapters/api/dog_facts/dog_facts_mappers.rs`)
```rust
impl ApiMapper<DogFactEntity, DogFactPresenter, DogFactPayload> for DogFactPresenterMapper {
    fn to_api(entity: DogFactEntity) -> DogFactPresenter {
        DogFactPresenter {
            fact_id: entity.fact_id,
            txt: entity.fact,
        }
    }

    fn to_entity(payload: DogFactPayload) -> DogFactEntity {
        DogFactEntity {
            fact_id: 0, // Will be set by database on insert
            fact: payload.fact,
        }
    }
}
```
- **Responsibility**: Data transformation between layers
- **What it does**:
  - `to_entity`: Converts API payload → Domain entity
  - `to_api`: Converts Domain entity → API presenter

### 2. Application Layer

#### Use Case (`src/application/usecases/create_dog_fact_usecase.rs`)
```rust
pub struct CreateDogFactUseCase<'a> {
    fact: &'a String,
    repository: &'a dyn DogFactsRepositoryAbstract,
}

impl<'a> AbstractUseCase<DogFactEntity> for CreateDogFactUseCase<'a> {
    async fn execute(&self) -> Result<DogFactEntity, ApiError> {
        let dog_fact = self.repository.create_dog_fact(self.fact.clone()).await;
        // Error handling...
    }
}
```
- **Responsibility**: Business logic orchestration
- **What it does**:
  1. Takes the fact text and repository reference
  2. Delegates to repository for data persistence
  3. Handles errors and converts them to domain errors
  4. Returns the created entity

#### Repository Abstract (`src/application/repositories/dog_facts_repository_abstract.rs`)
```rust
#[async_trait(?Send)]
pub trait DogFactsRepositoryAbstract {
    async fn create_dog_fact(&self, fact: String) -> Result<DogFactEntity, Box<dyn Error>>;
}
```
- **Responsibility**: Repository interface definition
- **What it does**: Defines the contract that repository implementations must follow
- **Why**: Allows dependency inversion - application layer depends on abstraction, not implementation

### 3. Domain Layer

#### Entity (`src/domain/dog_fact_entity.rs`)
```rust
#[derive(Debug, Clone)]
pub struct DogFactEntity {
    pub fact_id: i32,
    pub fact: String,
}
```
- **Responsibility**: Core business entity
- **What it does**: Represents a dog fact in the business domain
- **Why**: Pure business logic, no framework dependencies

### 4. Adapters Layer - SPI (Database)

#### Repository Implementation (`src/adapters/spi/db/db_dog_facts_repository.rs`)
```rust
#[async_trait(?Send)]
impl DogFactsRepositoryAbstract for DogFactsRepository {
    async fn create_dog_fact(&self, fact_text: String) -> Result<DogFactEntity, Box<dyn Error>> {
        let conn = self.db_connection.get_pool().get()?;
        
        let new_dog_fact = NewDogFact { fact: fact_text };
        
        let result = diesel::insert_into(dog_facts)
            .values(&new_dog_fact)
            .get_result::<DogFact>(&conn)?;
        
        Ok(DogFactDbMapper::to_entity(result))
    }
}
```
- **Responsibility**: Database persistence
- **What it does**:
  1. Gets database connection from pool
  2. Creates `NewDogFact` struct (Diesel insertable)
  3. Executes SQL INSERT using Diesel ORM
  4. Gets the created record with auto-generated ID
  5. Maps DB model back to domain entity
  6. Returns the entity

#### Database Model (`src/adapters/spi/db/models.rs`)
```rust
#[derive(Queryable, QueryableByName)]
#[table_name = "dog_facts"]
pub struct DogFact {
    pub id: i32,
    pub fact: String,
}
```
- **Responsibility**: Database table representation
- **What it does**: Maps to the `dog_facts` table structure

#### Database Mapper (`src/adapters/spi/db/db_mappers.rs`)
```rust
impl DbMapper<DogFactEntity, DogFact> for DogFactDbMapper {
    fn to_entity(model: DogFact) -> DogFactEntity {
        DogFactEntity {
            fact_id: model.id,
            fact: model.fact,
        }
    }
}
```
- **Responsibility**: Database ↔ Domain transformation
- **What it does**: Converts between database models and domain entities

## Data Transformation

Here's how data flows and transforms through the layers:

```
HTTP Request (JSON)
{
  "fact": "Dogs have three eyelids"
}
         ↓
[Payload] DogFactPayload { fact: "..." }
         ↓
[Mapper] to_entity()
         ↓
[Entity] DogFactEntity { fact_id: 0, fact: "..." }
         ↓
[Use Case] CreateDogFactUseCase.execute()
         ↓
[Repository] create_dog_fact()
         ↓
[DB Model] NewDogFact { fact: "..." }
         ↓
[SQL] INSERT INTO dog_facts (fact) VALUES (...)
         ↓
[DB Model] DogFact { id: 1, fact: "..." }  ← Auto-generated ID
         ↓
[Mapper] to_entity()
         ↓
[Entity] DogFactEntity { fact_id: 1, fact: "..." }
         ↓
[Mapper] to_api()
         ↓
[Presenter] DogFactPresenter { fact_id: 1, txt: "..." }
         ↓
HTTP Response (JSON)
{
  "fact_id": 1,
  "txt": "Dogs have three eyelids"
}
```

## Complete Example

### 1. Client sends request:
```bash
curl -X POST http://localhost:8888/api/v1/dogs/fact \
  -H "Content-Type: application/json" \
  -d '{"fact": "Dogs have three eyelids"}'
```

### 2. Request hits the route:
- Route: `/api/v1/dogs/fact` → `dog_facts_controllers::create_dog_fact`

### 3. Controller processes:
```rust
// Receives: DogFactPayload { fact: "Dogs have three eyelids" }
let dog_fact_entity = DogFactPresenterMapper::to_entity(payload.into_inner());
// Result: DogFactEntity { fact_id: 0, fact: "Dogs have three eyelids" }

let create_dog_fact_usecase = CreateDogFactUseCase::new(
    &dog_fact_entity.fact, 
    &data.dogs_repository
);
let dog_fact = create_dog_fact_usecase.execute().await;
// Result: DogFactEntity { fact_id: 1, fact: "Dogs have three eyelids" }

HttpResponse::Created().json(DogFactPresenterMapper::to_api(fact))
// Response: { "fact_id": 1, "txt": "Dogs have three eyelids" }
```

### 4. Use Case executes:
```rust
// Takes: "Dogs have three eyelids" and repository reference
let dog_fact = self.repository.create_dog_fact(self.fact.clone()).await;
// Returns: DogFactEntity with generated ID
```

### 5. Repository persists to database:
```rust
// Creates: NewDogFact { fact: "Dogs have three eyelids" }
// SQL: INSERT INTO dog_facts (fact) VALUES ('Dogs have three eyelids')
// Returns: DogFact { id: 1, fact: "Dogs have three eyelids" }
// Maps to: DogFactEntity { fact_id: 1, fact: "Dogs have three eyelids" }
```

### 6. Response sent to client:
```json
HTTP/1.1 201 Created
Content-Type: application/json

{
  "fact_id": 1,
  "txt": "Dogs have three eyelids"
}
```

## Key Design Principles

1. **Dependency Inversion**: Application layer depends on repository abstractions, not implementations
2. **Separation of Concerns**: Each layer has a single, well-defined responsibility
3. **Framework Independence**: Domain layer has no dependencies on frameworks
4. **Testability**: Each layer can be tested independently using mocks
5. **Data Transformation**: Mappers handle conversion between layer-specific data structures

## Benefits of This Architecture

- **Maintainability**: Clear boundaries make code easy to understand and modify
- **Testability**: Each layer can be unit tested in isolation
- **Flexibility**: Can swap database implementations without changing business logic
- **Scalability**: Easy to add new features following the same pattern
- **Independence**: Business logic is independent of frameworks and databases

