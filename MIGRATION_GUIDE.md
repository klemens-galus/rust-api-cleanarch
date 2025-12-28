# Database Migration Guide - Adding `created_at` Column

This guide explains how to add a new column (`created_at`) to the `dog_facts` table following clean architecture principles.

## Step-by-Step Process

### Step 1: Create the Migration

#### Option A: Using Diesel CLI (Recommended)

```bash
# Generate a new migration
diesel migration generate add_created_at_to_dog_facts

# This creates:
# migrations/YYYY-MM-DD-HHMMSS_add_created_at_to_dog_facts/up.sql
# migrations/YYYY-MM-DD-HHMMSS_add_created_at_to_dog_facts/down.sql
```

#### Option B: Manual Creation

The migration files have been created:
- `migrations/2025-12-24-152939_add_created_at_to_dog_facts/up.sql`
- `migrations/2025-12-24-152939_add_created_at_to_dog_facts/down.sql`

### Step 2: Write the Migration SQL

**up.sql** (adds the column):
```sql
ALTER TABLE "dog_facts" ADD COLUMN "created_at" TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP;
```

**down.sql** (removes the column):
```sql
ALTER TABLE "dog_facts" DROP COLUMN "created_at";
```

### Step 3: Run the Migration

```bash
# Run migrations
diesel migration run --database-url postgresql://postgres:postgres@localhost/animal_fact_db

# Or if using environment variable
diesel migration run
```

**Verify the migration:**
```bash
# Check migration status
diesel migration list
```

**Rollback if needed:**
```bash
# Rollback the last migration
diesel migration revert --database-url postgresql://postgres:postgres@localhost/animal_fact_db
```

### Step 4: Regenerate the Schema

After running the migration, Diesel will automatically update the schema file:

```bash
# Regenerate schema.rs (usually automatic, but can be done manually)
diesel print-schema > src/adapters/spi/db/schema.rs
```

The schema should now include:
```rust
diesel::table! {
    dog_facts (id) {
        id -> Int4,
        fact -> Varchar,
        created_at -> Timestamp,
    }
}
```

### Step 5: Update Domain Entity

Update `src/domain/dog_fact_entity.rs`:

```rust
use chrono::{DateTime, Utc};

#[derive(Debug, Clone)]
pub struct DogFactEntity {
    pub fact_id: i32,
    pub fact: String,
    pub created_at: DateTime<Utc>,
}

impl DogFactEntity {
    pub fn new(fact_id: i32, fact: String, created_at: DateTime<Utc>) -> Self {
        DogFactEntity { fact_id, fact, created_at }
    }
}
```

### Step 6: Update Database Model

Update `src/adapters/spi/db/models.rs`:

```rust
use crate::adapters::spi::db::schema::*;
use chrono::{DateTime, Utc};

#[derive(Queryable, QueryableByName)]
#[table_name = "dog_facts"]
pub struct DogFact {
    pub id: i32,
    pub fact: String,
    pub created_at: DateTime<Utc>,
}
```

### Step 7: Update Database Mapper

Update `src/adapters/spi/db/db_mappers.rs`:

```rust
impl DbMapper<DogFactEntity, DogFact> for DogFactDbMapper {
    fn to_db(entity: DogFactEntity) -> DogFact {
        DogFact {
            id: entity.fact_id,
            fact: entity.fact,
            created_at: entity.created_at,
        }
    }

    fn to_entity(model: DogFact) -> DogFactEntity {
        DogFactEntity {
            fact_id: model.id,
            fact: model.fact,
            created_at: model.created_at,
        }
    }
}
```

### Step 8: Update Repository Implementation

Update `src/adapters/spi/db/db_dog_facts_repository.rs`:

The `NewDogFact` struct needs to be updated. Since `created_at` has a default value, we can either:

**Option A: Don't include it in NewDogFact** (let database set it):
```rust
#[derive(Insertable)]
#[table_name = "dog_facts"]
struct NewDogFact {
    fact: String,
    // created_at is set by database DEFAULT
}
```

**Option B: Include it explicitly**:
```rust
use chrono::Utc;

#[derive(Insertable)]
#[table_name = "dog_facts"]
struct NewDogFact {
    fact: String,
    created_at: DateTime<Utc>,
}

// In create_dog_fact method:
let new_dog_fact = NewDogFact { 
    fact: fact_text,
    created_at: Utc::now(),
};
```

**Recommended: Option A** - Let the database handle the timestamp automatically.

### Step 9: Update API Mapper (if exposing in API)

Update `src/adapters/api/dog_facts/dog_facts_mappers.rs`:

```rust
impl ApiMapper<DogFactEntity, DogFactPresenter, DogFactPayload> for DogFactPresenterMapper {
    fn to_api(entity: DogFactEntity) -> DogFactPresenter {
        DogFactPresenter {
            fact_id: entity.fact_id,
            txt: entity.fact,
            created_at: entity.created_at, // Add this
        }
    }

    fn to_entity(payload: DogFactPayload) -> DogFactEntity {
        DogFactEntity {
            fact_id: 0,
            fact: payload.fact,
            created_at: Utc::now(), // Or use database default
        }
    }
}
```

### Step 10: Update Presenter (if exposing in API)

Update `src/adapters/api/dog_facts/dog_facts_presenters.rs`:

```rust
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct DogFactPresenter {
    pub fact_id: i32,
    pub txt: String,
    pub created_at: DateTime<Utc>, // Add this
}
```

### Step 11: Add Chrono Dependency

Add `chrono` to `Cargo.toml` if not already present:

```toml
[dependencies]
chrono = { version = "0.4", features = ["serde"] }
diesel = { version = "1.4", features = ["postgres", "r2d2", "chrono"] }
```

Note: The `chrono` feature in diesel enables DateTime support.

### Step 12: Update Tests

Update any tests that create `DogFactEntity` instances:

```rust
use chrono::Utc;

DogFactEntity {
    fact_id: 1,
    fact: String::from("test fact"),
    created_at: Utc::now(), // Add this
}
```

## Complete Migration Checklist

- [ ] Create migration files (up.sql and down.sql)
- [ ] Run the migration (`diesel migration run`)
- [ ] Verify schema was updated (`src/adapters/spi/db/schema.rs`)
- [ ] Update domain entity (`dog_fact_entity.rs`)
- [ ] Update database model (`models.rs`)
- [ ] Update database mapper (`db_mappers.rs`)
- [ ] Update repository implementation (`db_dog_facts_repository.rs`)
- [ ] Update API mapper (`dog_facts_mappers.rs`) - if exposing in API
- [ ] Update presenter (`dog_facts_presenters.rs`) - if exposing in API
- [ ] Add chrono dependency to `Cargo.toml`
- [ ] Update tests
- [ ] Test the migration (run and revert)
- [ ] Test creating a new dog fact
- [ ] Test retrieving dog facts (verify created_at is populated)

## Testing the Migration

### 1. Test Migration Up
```bash
diesel migration run
```

### 2. Verify in Database
```sql
-- Connect to PostgreSQL
psql -U postgres -d animal_fact_db

-- Check table structure
\d dog_facts

-- Should show:
--  Column    |            Type             | Collation | Nullable |                Default
-- -----------+-----------------------------+-----------+----------+------------------------------------
--  id        | integer                     |           | not null | nextval('dog_facts_id_seq'::regclass)
--  fact      | character varying            |           | not null |
--  created_at| timestamp without time zone |           | not null | CURRENT_TIMESTAMP
```

### 3. Test Creating a Fact
```bash
curl -X POST http://localhost:8888/api/v1/dogs/fact \
  -H "Content-Type: application/json" \
  -d '{"fact": "Test fact with timestamp"}'
```

### 4. Test Retrieving Facts
```bash
curl http://localhost:8888/api/v1/dogs/
```

### 5. Test Migration Down (Rollback)
```bash
diesel migration revert
```

## Common Issues and Solutions

### Issue 1: "Column already exists"
**Solution**: The migration was already run. Check with `diesel migration list`.

### Issue 2: "Cannot find type DateTime"
**Solution**: Add `chrono` dependency and enable `chrono` feature in diesel.

### Issue 3: "Default value not working"
**Solution**: Ensure the column has `DEFAULT CURRENT_TIMESTAMP` in the migration.

### Issue 4: "Schema not updated"
**Solution**: Run `diesel print-schema` to regenerate the schema file.

## Best Practices

1. **Always create both up and down migrations** - Allows rollback
2. **Test migrations in development first** - Before applying to production
3. **Use database defaults** - For timestamps, let the database set them
4. **Update all layers** - Domain → Application → Adapters
5. **Update tests** - Ensure tests reflect the new structure
6. **Version control migrations** - Commit migration files to git

## Next Steps

After completing the migration:

1. Update any existing data (if needed):
   ```sql
   UPDATE dog_facts SET created_at = CURRENT_TIMESTAMP WHERE created_at IS NULL;
   ```

2. Consider adding indexes if querying by date:
   ```sql
   CREATE INDEX idx_dog_facts_created_at ON dog_facts(created_at);
   ```

3. Update API documentation if exposing the field

4. Consider adding validation or business rules around the timestamp

