use async_trait::async_trait;

use crate::{
    application::{repositories::dog_facts_repository_abstract::DogFactsRepositoryAbstract, usecases::interfaces::AbstractUseCase, utils::error_handling_utils::ErrorHandlingUtils},
    domain::{dog_fact_entity::DogFactEntity, error::ApiError},
};

pub struct CreateDogFactUseCase<'a> {
    fact: &'a String,
    repository: &'a dyn DogFactsRepositoryAbstract,
}

impl<'a> CreateDogFactUseCase<'a> {
    pub fn new(fact: &'a String, repository: &'a dyn DogFactsRepositoryAbstract) -> Self {
        CreateDogFactUseCase { fact, repository }
    }
}

#[async_trait(?Send)]
impl<'a> AbstractUseCase<DogFactEntity> for CreateDogFactUseCase<'a> {
    async fn execute(&self) -> Result<DogFactEntity, ApiError> {
        let dog_fact = self.repository.create_dog_fact(self.fact.clone()).await;

        match dog_fact {
            Ok(dog_fact) => Ok(dog_fact),
            Err(e) => Err(ErrorHandlingUtils::application_error("Cannot create dog fact", Some(e))),
        }
    }
}

#[cfg(test)]
mod tests {
use super::*;
use chrono::Utc;
use std::io::{Error, ErrorKind};

use crate::{application::repositories::dog_facts_repository_abstract::MockDogFactsRepositoryAbstract, domain::dog_fact_entity::DogFactEntity};

    #[actix_rt::test]
    async fn test_should_return_error_with_generic_message_when_unexpected_repo_error() {
        // given the "create dog fact" usecase repo with an unexpected random error
        let mut dog_fact_repository = MockDogFactsRepositoryAbstract::new();
        let fact = String::from("test fact");
        dog_fact_repository
            .expect_create_dog_fact()
            .with(mockall::predicate::function(|s: &String| s == "test fact"))
            .times(1)
            .returning(|_| Err(Box::new(Error::new(ErrorKind::Other, "oh no!"))));

        // when calling usecase
        let create_dog_fact_usecase = CreateDogFactUseCase::new(&fact, &dog_fact_repository);
        let data = create_dog_fact_usecase.execute().await;

        // then exception
        assert!(data.is_err());
        let result = data.unwrap_err();
        assert_eq!("Cannot create dog fact", result.message);
    }

    #[actix_rt::test]
    async fn test_should_return_created_dog_fact() {
        // given the "create dog fact" usecase repo returning a created entity
        let mut dog_fact_repository = MockDogFactsRepositoryAbstract::new();
        let fact = String::from("test fact");
        dog_fact_repository
            .expect_create_dog_fact()
            .with(mockall::predicate::function(|s: &String| s == "test fact"))
            .times(1)
            .returning(|_| {
                Ok(DogFactEntity {
                    fact_id: 1,
                    fact: String::from("test fact"),
                    created_at: Utc::now(),
                })
            });

        // when calling usecase
        let create_dog_fact_usecase = CreateDogFactUseCase::new(&fact, &dog_fact_repository);
        let data = create_dog_fact_usecase.execute().await.unwrap();

        // then assert the result is the expected entity
        assert_eq!(data.fact_id, 1);
        assert_eq!(data.fact, "test fact");
    }
}

