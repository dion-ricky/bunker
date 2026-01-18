mod db;
mod crypto;
use std::{io};
use actix_web::{get, App, HttpResponse, HttpServer, Responder};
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
async fn serve(port: &str) -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
            .service(index)
    })
    .bind(format!("127.0.0.1:{}", port))?
    .run()
    .await
}

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(long, action(clap::ArgAction::SetTrue))]
    init: bool,

    #[arg(long, action(clap::ArgAction::SetTrue))]
    serve: bool,

    #[arg(long, action(clap::ArgAction::SetTrue))]
    seal: bool,

    #[arg(long, action(clap::ArgAction::SetTrue))]
    unseal: bool,

    #[arg(long, default_value = "9898")]
    port: String,
}

fn main() {
    let args = Args::parse();

    if args.seal {
        let mut input = String::new();
        println!("Master key:");
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");

        let input = input.trim();
        db::seal(input.as_bytes());
        return;
    }

    if args.unseal {
        let mut input = String::new();
        println!("Master key:");
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");
        let input = input.trim();
        db::unseal(input.as_bytes());
        return;
    }

    if args.init {
        db::init();
    }

    if args.serve {
        serve(&args.port).unwrap();
    }
}