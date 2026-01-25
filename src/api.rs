use crate::spec::Bunker;
use crate::{crypto, db};
use actix_web::{HttpResponse, Responder, delete, get, post, put, web};

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(list_bunkers)
        .service(get_bunker)
        .service(get_decrypted_bunker)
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
        Err(_) => HttpResponse::InternalServerError().body("Failed to fetch bunkers"),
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

#[get("/bunkers/{id}/decrypted")]
async fn get_decrypted_bunker(path: web::Path<i32>) -> impl Responder {
    if db::is_db_sealed() {
        return HttpResponse::Forbidden().body("Bunker is sealed");
    }
    let id = path.into_inner();
    match db::get_bunker_by_id(id) {
        Ok(Some(bunker)) => {
            let db_key = match db::get_db_key() {
                Ok(key) => key,
                Err(_) => return HttpResponse::InternalServerError().body("Failed to retrieve database key"),
            };
            let decrypted_payload = match crypto::decrypt(
                &hex::decode(&bunker.payload.split("||").nth(1).unwrap()).unwrap(),
                &hex::decode(&bunker.payload.split("||").nth(0).unwrap()).unwrap(),
                db_key,
            ) {
                Ok(data) => String::from_utf8_lossy(&data).into_owned(),
                Err(_) => return HttpResponse::InternalServerError().body("Failed to decrypt payload"),
            };
            HttpResponse::Ok().json(decrypted_payload)
        }
        Ok(None) => HttpResponse::NotFound().body("Bunker not found"),
        Err(_) => HttpResponse::InternalServerError().body("Failed to fetch bunker"),
    }
}

#[post("/bunkers")]
async fn create_bunker(bunker: web::Json<Bunker>) -> impl Responder {
    if db::is_db_sealed() {
        return HttpResponse::Forbidden().body("Bunker is sealed");
    }

    let db_key = match db::get_db_key() {
        Ok(key) => key,
        Err(_) => {
            return HttpResponse::InternalServerError().body("Failed to retrieve database key");
        }
    };

    let mut new_bunker = bunker.into_inner();
    let nonce = crypto::generate_nonce();
    let encr_payload = crypto::encrypt(
        &new_bunker.payload.as_bytes(),
        db_key,
        &nonce,
    );

    new_bunker.payload = match encr_payload {
        Ok(data) => hex::encode(data) + "||" + &hex::encode(nonce),
        Err(_) => {
            return HttpResponse::InternalServerError().body("Failed to encrypt bunker payload");
        }
    };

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
