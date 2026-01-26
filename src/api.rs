use crate::context::Context;
use crate::spec::Bunker;
use crate::spec::UnsealRequest;
use crate::{crypto, db};
use actix_web::{HttpResponse, Responder, delete, get, post, put, web};

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(list_bunkers)
        .service(get_bunker)
        .service(get_decrypted_bunker)
        .service(create_bunker)
        .service(update_bunker)
        .service(delete_bunker)
        .service(unseal)
        .service(seal);
}

#[post("/unseal")]
async fn unseal(
    unseal_req: web::Json<UnsealRequest>,
    context: web::Data<Context>,
) -> impl Responder {
    let master_salt = db::get_master_salt().unwrap();
    let db_key = crypto::generate_key(unseal_req.master_key.as_bytes(), &master_salt);
    let mut ctx_db_key = context.db_key.lock().unwrap();
    *ctx_db_key = Some(db_key);
    HttpResponse::Ok().body("Database unsealed successfully")
}

#[post("/seal")]
async fn seal(context: web::Data<Context>) -> impl Responder {
    let mut ctx_db_key = context.db_key.lock().unwrap();
    *ctx_db_key = None;
    HttpResponse::Ok().body("Database sealed successfully")
}

#[get("/bunkers")]
async fn list_bunkers() -> impl Responder {
    match db::get_all_bunkers() {
        Ok(bunkers) => HttpResponse::Ok().json(bunkers),
        Err(_) => HttpResponse::InternalServerError().body("Failed to fetch bunkers"),
    }
}

#[get("/bunkers/{id}")]
async fn get_bunker(path: web::Path<i32>) -> impl Responder {
    let id = path.into_inner();
    match db::get_bunker_by_id(id) {
        Ok(Some(bunker)) => HttpResponse::Ok().json(bunker),
        Ok(None) => HttpResponse::NotFound().body("Bunker not found"),
        Err(_) => HttpResponse::InternalServerError().body("Failed to fetch bunker"),
    }
}

#[get("/bunkers/{id}/decrypted")]
async fn get_decrypted_bunker(path: web::Path<i32>, context: web::Data<Context>) -> impl Responder {
    let db_key_guard = context.db_key.lock().unwrap();
    let db_key = match &*db_key_guard {
        Some(key) => key,
        None => return HttpResponse::Unauthorized().body("Database is sealed. Unseal it first."),
    };

    let id = path.into_inner();
    match db::get_bunker_by_id(id) {
        Ok(Some(bunker)) => {
            let decrypted_payload = match crypto::decrypt(
                &hex::decode(&bunker.payload.split("||").nth(1).unwrap()).unwrap(),
                &hex::decode(&bunker.payload.split("||").nth(0).unwrap()).unwrap(),
                db_key,
            ) {
                Ok(data) => String::from_utf8_lossy(&data).into_owned(),
                Err(_) => {
                    return HttpResponse::InternalServerError().body("Failed to decrypt payload");
                }
            };
            HttpResponse::Ok().json(decrypted_payload)
        }
        Ok(None) => HttpResponse::NotFound().body("Bunker not found"),
        Err(_) => HttpResponse::InternalServerError().body("Failed to fetch bunker"),
    }
}

#[post("/bunkers")]
async fn create_bunker(bunker: web::Json<Bunker>, context: web::Data<Context>) -> impl Responder {
    let db_key_guard = context.db_key.lock().unwrap();
    let db_key = match &*db_key_guard {
        Some(key) => key,
        None => return HttpResponse::Unauthorized().body("Database is sealed. Unseal it first."),
    };

    let mut new_bunker = bunker.into_inner();
    let nonce = crypto::generate_nonce();
    let encr_payload = crypto::encrypt(&new_bunker.payload.as_bytes(), db_key, &nonce);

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
async fn update_bunker(
    path: web::Path<i32>,
    bunker: web::Json<Bunker>,
    context: web::Data<Context>,
) -> impl Responder {
    let db_key_guard = context.db_key.lock().unwrap();
    let db_key = match &*db_key_guard {
        Some(key) => key,
        None => return HttpResponse::Unauthorized().body("Database is sealed. Unseal it first."),
    };

    let id = path.into_inner();
    let mut updated_bunker = bunker.into_inner();

    updated_bunker.payload = match crypto::encrypt(
        &updated_bunker.payload.as_bytes(),
        db_key,
        &crypto::generate_nonce(),
    ) {
        Ok(data) => hex::encode(data),
        Err(_) => {
            return HttpResponse::InternalServerError().body("Failed to encrypt bunker payload");
        }
    };

    match db::update_bunker(id, &updated_bunker) {
        Ok(Some(bunker)) => HttpResponse::Ok().json(bunker),
        Ok(None) => HttpResponse::NotFound().body("Bunker not found"),
        Err(_) => HttpResponse::InternalServerError().body("Failed to update bunker"),
    }
}

#[delete("/bunkers/{id}")]
async fn delete_bunker(path: web::Path<i32>) -> impl Responder {
    let id = path.into_inner();
    match db::mark_bunker_deleted(id) {
        Ok(true) => HttpResponse::NoContent().finish(),
        Ok(false) => HttpResponse::NotFound().body("Bunker not found"),
        Err(_) => HttpResponse::InternalServerError().body("Failed to delete bunker"),
    }
}
