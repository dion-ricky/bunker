use crate::db;
use crate::spec::Bunker;
use actix_web::{HttpResponse, Responder, get, post, put, delete, web};

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(list_bunkers)
        .service(get_bunker)
        .service(create_bunker)
        .service(update_bunker)
        .service(delete_bunker);
}

#[get("/bunkers")]
async fn list_bunkers() -> impl Responder {
    if db::is_db_sealed() {
        return HttpResponse::Forbidden().body("Bunker is sealed");
    }
    match db::get_all_bunkers() {
        Ok(bunkers) => HttpResponse::Ok().json(bunkers),
        Err(_) => HttpResponse::InternalServerError().body("Failed to fetch bunkers")
    }
}

#[get("/bunkers/{id}")]
async fn get_bunker(path: web::Path<i32>) -> impl Responder {
    if db::is_db_sealed() {
        return HttpResponse::Forbidden().body("Bunker is sealed");
    }
    let id = path.into_inner();
    match db::get_bunker_by_id(id) {
        Ok(Some(bunker)) => HttpResponse::Ok().json(bunker),
        Ok(None) => HttpResponse::NotFound().body("Bunker not found"),
        Err(_) => HttpResponse::InternalServerError().body("Failed to fetch bunker"),
    }
}

#[post("/bunkers")]
async fn create_bunker(bunker: web::Json<Bunker>) -> impl Responder {
    if db::is_db_sealed() {
        return HttpResponse::Forbidden().body("Bunker is sealed");
    }
    let new_bunker = bunker.into_inner();
    match db::insert_bunker(&new_bunker) {
        Ok(inserted) => HttpResponse::Created().json(inserted),
        Err(_) => HttpResponse::InternalServerError().body("Failed to create bunker"),
    }
}

#[put("/bunkers/{id}")]
async fn update_bunker(path: web::Path<i32>, bunker: web::Json<Bunker>) -> impl Responder {
    if db::is_db_sealed() {
        return HttpResponse::Forbidden().body("Bunker is sealed");
    }
    let id = path.into_inner();
    let updated_bunker = bunker.into_inner();
    match db::update_bunker(id, &updated_bunker) {
        Ok(Some(bunker)) => HttpResponse::Ok().json(bunker),
        Ok(None) => HttpResponse::NotFound().body("Bunker not found"),
        Err(_) => HttpResponse::InternalServerError().body("Failed to update bunker"),
    }
}

#[delete("/bunkers/{id}")]
async fn delete_bunker(path: web::Path<i32>) -> impl Responder {
    if db::is_db_sealed() {
        return HttpResponse::Forbidden().body("Bunker is sealed");
    }
    let id = path.into_inner();
    match db::mark_bunker_deleted(id) {
        Ok(true) => HttpResponse::NoContent().finish(),
        Ok(false) => HttpResponse::NotFound().body("Bunker not found"),
        Err(_) => HttpResponse::InternalServerError().body("Failed to delete bunker"),
    }
}

