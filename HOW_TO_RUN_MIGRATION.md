# How to Run Migrations

## ✅ Migration Files Already Created

The migration files have already been created for you:
- `migrations/2025-12-24-152939_add_created_at_to_dog_facts/up.sql`
- `migrations/2025-12-24-152939_add_created_at_to_dog_facts/down.sql`

## 🚀 Just Run the Migration

You don't need to create anything manually. Just run:

```bash
# Option 1: With explicit database URL
diesel migration run --database-url postgresql://postgres:postgres@localhost/animal_fact_db

# Option 2: Using .env file (if DATABASE_URL is set)
diesel migration run
```

That's it! The migration will add the `created_at` column to your database.

## 📝 For Future Migrations

If you need to create a new migration in the future, use Diesel CLI:

### Step 1: Generate Migration Files
```bash
diesel migration generate add_column_name_to_table_name
```

This automatically creates:
- `migrations/YYYY-MM-DD-HHMMSS_add_column_name_to_table_name/up.sql`
- `migrations/YYYY-MM-DD-HHMMSS_add_column_name_to_table_name/down.sql`

### Step 2: Edit the SQL Files
Open the generated files and write your SQL:

**up.sql** (what to do):
```sql
ALTER TABLE "dog_facts" ADD COLUMN "new_column" VARCHAR;
```

**down.sql** (how to undo):
```sql
ALTER TABLE "dog_facts" DROP COLUMN "new_column";
```

### Step 3: Run the Migration
```bash
diesel migration run
```

### Step 4: Regenerate Schema (if needed)
```bash
diesel print-schema
```

## 🔄 Common Migration Commands

```bash
# List all migrations and their status
diesel migration list

# Run all pending migrations
diesel migration run

# Revert the last migration
diesel migration revert

# Revert all migrations
diesel migration revert --all
```

## 📋 Current Status

For your current migration (`add_created_at_to_dog_facts`):

1. ✅ Migration files created
2. ⏳ **You need to run**: `diesel migration run`
3. ⏳ Schema will auto-update after migration runs

## 🎯 Quick Start

Right now, just run:
```bash
diesel migration run
```

Then test it:
```bash
curl -X POST http://localhost:8888/api/v1/dogs/fact \
  -H "Content-Type: application/json" \
  -d '{"fact": "Test fact"}'
```

The response should now include `created_at`!

