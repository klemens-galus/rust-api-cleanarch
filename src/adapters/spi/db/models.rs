use crate::adapters::spi::db::schema::*;
use chrono::{DateTime, Utc};

#[derive(Queryable, QueryableByName)]
#[table_name = "dog_facts"]
pub struct DogFact {
    pub id: i32,
    pub fact: String,
    pub created_at: DateTime<Utc>,
}
