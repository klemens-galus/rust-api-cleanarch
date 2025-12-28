use crate::{
    adapters::api::{
        dog_facts::{dog_facts_mappers::DogFactPresenterMapper, dog_facts_payloads::DogFactPayload, dog_facts_presenters::DogFactPresenter},
        shared::{app_state::AppState, error_presenter::ErrorReponse},
    },
    application::{
        mappers::api_mapper::ApiMapper,
        usecases::{create_dog_fact_usecase::CreateDogFactUseCase, get_all_dog_facts_usecase::GetAllDogFactsUseCase, get_one_dog_fact_by_id_usecase::GetOneDogFactByIdUseCase, interfaces::AbstractUseCase},
    },
    domain::{dog_fact_entity::DogFactEntity, error::ApiError},
};
use actix_web::{get, post, web, HttpResponse};
use serde::Serialize;

#[derive(Serialize)]
struct SuccessResponse {
    success: bool,
}

pub fn routes(cfg: &mut web::ServiceConfig) {
    cfg.service(get_all_dog_facts).service(get_one_dog_fact_by_id).service(create_dog_fact);
}

#[get("")]
async fn get_all_dog_facts(data: web::Data<AppState>) -> Result<HttpResponse, ErrorReponse> {
    let get_all_dog_facts_usecase = GetAllDogFactsUseCase::new(&data.dogs_repository);
    let dog_facts: Result<Vec<DogFactEntity>, ApiError> = get_all_dog_facts_usecase.execute().await;

    dog_facts
        .map_err(ErrorReponse::map_io_error)
        .map(|facts| HttpResponse::Ok().json(facts.into_iter().map(DogFactPresenterMapper::to_api).collect::<Vec<DogFactPresenter>>()))
}

#[get("/{fact_id}")]
async fn get_one_dog_fact_by_id(data: web::Data<AppState>, path: web::Path<(i32,)>) -> Result<HttpResponse, ErrorReponse> {
    let fact_id = path.into_inner().0;
    let get_one_dog_fact_by_id_usecase = GetOneDogFactByIdUseCase::new(&fact_id, &data.dogs_repository);
    let dog_fact = get_one_dog_fact_by_id_usecase.execute().await;

    dog_fact
        .map_err(ErrorReponse::map_io_error)
        .map(|fact| HttpResponse::Ok().json(DogFactPresenterMapper::to_api(fact)))
}

#[post("/fact")]
async fn create_dog_fact(data: web::Data<AppState>, payload: web::Json<DogFactPayload>) -> Result<HttpResponse, ErrorReponse> {
    let dog_fact_entity = DogFactPresenterMapper::to_entity(payload.into_inner());
    let create_dog_fact_usecase = CreateDogFactUseCase::new(&dog_fact_entity.fact, &data.dogs_repository);
    let dog_fact = create_dog_fact_usecase.execute().await;

    dog_fact
        .map_err(ErrorReponse::map_io_error)
        .map(|_| HttpResponse::Created().json(SuccessResponse { success: true }))
}
