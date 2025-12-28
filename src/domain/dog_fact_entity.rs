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
