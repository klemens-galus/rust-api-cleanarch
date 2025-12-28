use crate::adapters::{api::dog_facts::dog_facts_payloads::DogFactPayload, api::dog_facts::dog_facts_presenters::DogFactPresenter};
use crate::application::mappers::api_mapper::ApiMapper;
use crate::domain::dog_fact_entity::DogFactEntity;
use chrono::Utc;

pub struct DogFactPresenterMapper {}

impl ApiMapper<DogFactEntity, DogFactPresenter, DogFactPayload> for DogFactPresenterMapper {
    fn to_api(entity: DogFactEntity) -> DogFactPresenter {
        DogFactPresenter {
            fact_id: entity.fact_id,
            txt: entity.fact,
            created_at: entity.created_at,
        }
    }

    fn to_entity(payload: DogFactPayload) -> DogFactEntity {
        DogFactEntity {
            fact_id: 0, // Will be set by database on insert
            fact: payload.fact,
            created_at: Utc::now(), // Will be overridden by database default, but needed for entity creation
        }
    }
}
