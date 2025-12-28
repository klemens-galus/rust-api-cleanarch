use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct DogFactPresenter {
    pub fact_id: i32,
    pub txt: String,
    pub created_at: DateTime<Utc>,
}
