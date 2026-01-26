mod api;
mod context;
mod crypto;
mod db;
mod spec;
use actix_web::{App, HttpServer, web};
use clap::Parser;

#[actix_web::main]
async fn serve(port: &str, context: context::Context) -> std::io::Result<()> {
    let context = web::Data::new(context);
    HttpServer::new(move || {
        App::new()
            .app_data(context.clone())
            .service(web::scope("/api").configure(api::config))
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

    #[arg(long, default_value = "9898")]
    port: String,
}

fn main() {
    let args = Args::parse();
    let context = context::Context { db_key: std::sync::Mutex::new(None) };

    if args.serve {
        serve(&args.port, context).unwrap();
    }

    if args.init {
        let salt = crypto::generate_salt();
        db::init(&salt);
    }
}
