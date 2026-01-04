use axum::{Json, Router, extract::Request as AxumRequest, http::StatusCode, routing::post};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tower_http::cors::CorsLayer;

mod mcp;
mod pokemon;

use mcp::{Request, Response, not_found_error};
use pokemon::get_all_pokemons;

use crate::pokemon::{Pokemon, PokemonDetail};

#[derive(Clone)]
pub struct AppState {
    pub pokemons: Arc<RwLock<Vec<Pokemon>>>,
    pub pokemon_details: Arc<RwLock<HashMap<u32, PokemonDetail>>>,
}

#[tokio::main]
async fn main() {
    // initialize tracing with a default level of info
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    // load all Pokemon into memory at startup
    tracing::info!("Loading all Pokemon into memory...");
    let start = std::time::Instant::now();
    let pokemons = match get_all_pokemons().await {
        Ok(pokemons) => {
            let duration = start.elapsed();
            tracing::info!(
                "Successfully loaded {} Pokemon in {:.2}s",
                pokemons.len(),
                duration.as_secs_f64()
            );
            pokemons
        }
        Err(e) => {
            tracing::error!("Failed to load Pokemon: {}", e);
            panic!("Cannot start server without Pokemon data");
        }
    };

    // create shared state
    let state = AppState {
        pokemons: Arc::new(RwLock::new(pokemons)),
        pokemon_details: Arc::new(RwLock::new(HashMap::new())),
    };

    // build our application with a route
    let app = Router::new()
        .route("/mcp", post(mcp_handler))
        .fallback(fallback_handler)
        .layer(CorsLayer::permissive())
        .with_state(state);

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

// Fallback handler that dumps all unmatched requests
async fn fallback_handler(req: AxumRequest) -> StatusCode {
    println!("\n=== Fallback Handler - Unmatched Request ===");
    println!("Method: {}", req.method());
    println!("URI: {}", req.uri());
    println!("Version: {:?}", req.version());
    println!("Headers:");
    for (name, value) in req.headers() {
        println!("  {}: {:?}", name, value);
    }

    // Try to read the body
    let (_parts, body) = req.into_parts();
    let bytes = axum::body::to_bytes(body, usize::MAX)
        .await
        .unwrap_or_default();

    if !bytes.is_empty() {
        let body_str = String::from_utf8_lossy(&bytes);
        tracing::info!("Body: {}", body_str);
        println!("Body: {}", body_str);
    } else {
        tracing::info!("Body: (empty)");
        println!("Body: (empty)");
    }
    println!("==========================================\n");

    StatusCode::NOT_FOUND
}

#[axum::debug_handler]
async fn mcp_handler(
    axum::extract::State(state): axum::extract::State<AppState>,
    Json(request): Json<Request>,
) -> Json<Response> {
    tracing::info!("Received request: {:?}", request);

    let response = match request.method.as_str() {
        "initialize" => mcp::initialize(request),
        "resources/list" => mcp::resources::list_resources(request),
        "resources/read" => mcp::resources::read_resource(request, state).await,
        "prompts/list" => mcp::prompts::list_prompts(request),
        "prompts/get" => mcp::prompts::get_prompt(request),
        "tools/list" => mcp::tools::list_tools(request),
        "tools/call" => mcp::tools::call_tool(request, state).await,
        _ => {
            tracing::warn!("Unknown method: {}", request.method);
            Response::new(
                request.id,
                not_found_error(format!("Method not found: {}", request.method)),
            )
        }
    };

    Json(response)
}
