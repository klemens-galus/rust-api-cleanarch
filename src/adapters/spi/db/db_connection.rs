use diesel::{pg::PgConnection, r2d2::ConnectionManager};

type DbPool = r2d2::Pool<ConnectionManager<PgConnection>>;

pub struct DbConnection {
    pub db_name: String,
}

impl DbConnection {
    pub fn get_pool(&self) -> DbPool {
        let database_url = dotenv::var("DATABASE_URL").expect("DATABASE_URL must be set");
        let database = format!("{}/{}", database_url, &self.db_name);

        let manager = ConnectionManager::<PgConnection>::new(&database);

        // Configure pool with smaller size to prevent connection exhaustion
        // Especially important for tests running in parallel
        r2d2::Pool::builder()
            .max_size(5) // Reduced from default 10 to prevent "too many clients" errors
            .build(manager)
            .expect("Failed to create database connection pool")
    }
}
