use actix_web::{App, HttpRequest, HttpResponse, HttpServer, Responder, web};

async fn health_check() -> impl Responder {
    HttpResponse::Ok()
}

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    HttpServer::new(|| App::new().route("/health", web::get().to(health_check)))
        .bind("127.0.0.1:8000")?
        .run()
        .await
}

fn main() {
    let x: u32 = 4;
    let y: u32 = 5;
    let mut z: u32 = x + y;
    println!("{z}");
}
