mod db;
use actix_web::{get, post, web, App, HttpResponse, HttpServer, Responder};
use rusqlite::Connection;
use clap::Parser;

#[get("/")]
async fn index() -> impl Responder {
    let conn = Connection::open("db/database.db").unwrap();
    let mut stmt = conn.prepare("SELECT message FROM hello WHERE id = 1").unwrap();
    let message: String = stmt.query_row([], |row| row.get(0)).unwrap();
    HttpResponse::Ok().body(message)
}

#[actix_web::main]
async fn serve() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
            .service(index)
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(long, action(clap::ArgAction::SetTrue))]
    init: bool,

    #[arg(long, action(clap::ArgAction::SetTrue))]
    serve: bool,
}

fn main() {
    let args = Args::parse();

    if args.init {
        db::init();
    }

    if args.serve {
        serve().unwrap();
    }
}