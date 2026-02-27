use actix_web::{
    get,
    post,
    web,
    App,
    HttpResponse,
    HttpServer,
    Responder
};
use serde::Serialize;
use rand::seq::SliceRandom;
use std::collections::HashSet;
use utoipa::ToSchema;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

#[derive(OpenApi)]
#[openapi(
    paths(
        hello,
        test,
        anagram,
        echo,
        manual_hello
    ),
    components(schemas(MResponse, MParams))
)]
struct ApiDoc;

use log::{
    info
    // , debug
    // , warn
    // , error
    // , trace
};
/*
    info!("user logged in: id={}", user_id);
    debug!("request body: {:?}", body);
    warn!("retry attempt {}", n);
    error!("database connection failed: {}", e);
    trace!("entered function");
*/

#[derive(Serialize, ToSchema)]
struct MResponse {
    message: String,
    status: u32,
    params: MParams,
    data: Vec<String>,
}

#[derive(Serialize, ToSchema)]
struct MParams {
    count: u32,
    limit: u32,
    page: u32,
    next_page: u32,
    previous_page: u32,
    total_pages: u32,
    total_items: u32,
}

struct RespArray {
    data: Vec<String>,
}

// This is a test endpoint to return a "Hello world!" message
#[utoipa::path(
    get,
    path = "/",
    responses((status = 200, description = "Hello world"))
)]
#[get("/")]
async fn hello() -> impl Responder {
    HttpResponse::Ok().body("Hello world!")
}

/// This is a test endpoint to return a JSON response with the following data:
/// - message: "Success"
/// - status: 200
/// - params: MParams
/// - data: Vec<String>
#[utoipa::path(
    get,
    path = "/test",
    responses((status = 200, description = "Test JSON response", body = MResponse))
)]
#[get("/test")]
async fn test() -> impl Responder {
    let resp_array = RespArray { data: vec!["item1".to_string(), "item2".to_string(), "item3".to_string()] };

    let data= MResponse {
        message: "Success".to_string(),
        status: 200,
        params: MParams {
            count: 10,
            limit: 10,
            page: 1,
            next_page: 2,
            previous_page: 0,
            total_pages: 1,
            total_items: 10,
        },
        data: resp_array.data,
    };
    /* Return the JSON response */
    HttpResponse::Ok().json(data)
}

/// This function generates 300 unique anagrams for a given word or words(s).
/// - input: &str - The word to generate anagrams for.
/// - returns: Vec<String> - A vector of 300 unique anagrams.
fn generate_anagram(input: &str) -> Vec<String> {
    // trace!("---> Entered generate_anagram function");
    info!("---> Entered generate_anagram function");
    info!("---> input={}", input);
    let mut rng = rand::thread_rng();
    let mut seen: HashSet<String> = HashSet::new();
    let chars: Vec<char> = input.chars().collect();

    if chars.is_empty() {
        return vec![];
    }

    let max_attempts = 10000;
    for _ in 0..max_attempts {
        if seen.len() == 300 {
            break;
        }
        let mut shuffled = chars.clone();
        shuffled.shuffle(&mut rng);
        let s: String = shuffled.into_iter().collect();
        seen.insert(s);
    }

    seen.into_iter().take(300).collect()
}

/// This endpoint generates 300 unique anagrams for a given word or words(s).
/// - word: web::Path<String> - The word to generate anagrams for.
/// - returns: impl Responder - A JSON response with the following data:
///   - message: "Success"
///   - status: 200
///   - params: MParams
///   - data: Vec<String>
#[utoipa::path(
    get,
    path = "/anagram/{word}",
    params(("word" = String, Path, description = "Word to anagram")),
    responses((status = 200, description = "List of anagrams", body = MResponse))
)]
#[get("/anagram/{word}")]
async fn anagram(word: web::Path<String>) -> impl Responder {
    // trace!("---> Entered anagram endpoint");
    info!("---> Entered anagram endpoint");
    info!("---> word={}", word);
    let anagrams = generate_anagram(&word);
    info!("---> anagrams generated count: {}", anagrams.len());
    let data = MResponse {
        message: "Success".to_string(),
        status: 200,
        params: MParams {
            count: anagrams.len() as u32,
            limit: anagrams.len() as u32,
            page: 1,
            next_page: 1,
            previous_page: 0,
            total_pages: 1,
            total_items: anagrams.len() as u32,
        },
        data: anagrams,
    };

    HttpResponse::Ok().json(data)
}

/// This endpoint echoes the request body.
#[utoipa::path(
    post,
    path = "/echo",
    request_body = String,
    responses((status = 200, description = "Echoed body"))
)]
#[post("/echo")]
async fn echo(req_body: String) -> impl Responder {
    HttpResponse::Ok().body(req_body)
}

/// This endpoint returns a "Hey there!" message.
#[utoipa::path(
    get,
    path = "/hey",
    responses((status = 200, description = "Manual hello"))
)]
async fn manual_hello() -> impl Responder {
    HttpResponse::Ok().body("Hey there!")
}

// Main function to start the server
#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init();
    log::info!("Starting server on port 8080");
   
    let openapi = ApiDoc::openapi();

    log::info!("API Endpoints: http://localhost:8080/...");
    log::info!("Swagger UI: http://localhost:8080/swagger-ui/");

    HttpServer::new(move || {
        App::new()
            .service(hello)
            .service(test)
            .service(echo)
            .service(anagram)
            .route("/hey", web::get().to(manual_hello))
            .service(SwaggerUi::new("/swagger-ui/{_:.*}").url("/api-docs/openapi.json", openapi.clone()))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}