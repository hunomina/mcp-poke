use crate::AppState;
use crate::mcp::{Request, Response};
use crate::pokemon::{get_all_pokemon_types, get_pokemon_detail};

pub fn list_resources(request: Request) -> Response {
    tracing::info!("Listing resources with request: {:?}", request);

    Response::new(
        request.id,
        serde_json::json!({
            "resources": [
                {
                    "uri": "file:///file.txt",
                    "name": "file.txt",
                    "title": "Example File",
                    "description": "An example resource file",
                    "mimeType": "text/plain",
                },
                {
                    "uri": "pokemon://types",
                    "name": "pokemon-types",
                    "title": "Pokemon Types",
                    "description": "List of all Pokemon types",
                    "mimeType": "application/json",
                },
                {
                    "uri": "pokemon://list",
                    "name": "pokemon-list",
                    "title": "Pokemon List",
                    "description": "List of all Pokemon",
                    "mimeType": "application/json",
                },
                {
                    "uri": "pokemon://id-{id}",
                    "name": "pokemon-details",
                    "title": "Pokemon Details",
                    "description": "Get detailed information about a specific Pokemon by ID or name (e.g., pokemon://id-1 or pokemon://id-pikachu)",
                    "mimeType": "application/json",
                }
            ]
        }),
    )
}

pub async fn read_resource(request: Request, state: AppState) -> Response {
    tracing::info!("Reading resource with request: {:?}", request);

    // Extract URI from params
    let uri = request.params["uri"].as_str().unwrap_or("");

    match uri {
        "file:///file.txt" => read_test_file_content(&request).await,
        "pokemon://types" => list_pokemon_types(&request).await,
        "pokemon://list" => list_pokemons(&request, &state).await,
        uri if uri.starts_with("pokemon://id-") => get_pokemon_details(&request, state, uri).await,
        _ => Response::new(
            request.id,
            serde_json::json!({
                "error": {
                    "code": -32002,
                    "message": format!("Unknown resource URI: {}", uri)
                }
            }),
        ),
    }
}

async fn read_test_file_content(request: &Request) -> Response {
    // Read the file content
    match tokio::fs::read_to_string("file.txt").await {
        Ok(content) => Response::new(
            request.id,
            serde_json::json!({
                "contents": [{
                    "uri": "file:///file.txt",
                    "mimeType": "text/plain",
                    "title": "Example File",
                    "description": "An example resource file",
                    "text": content
                }]
            }),
        ),
        Err(e) => {
            tracing::error!("Failed to read file: {}", e);
            Response::new(
                request.id,
                serde_json::json!({
                    "error": {
                        "code": -32000,
                        "message": format!("Failed to read file: {}", e)
                    }
                }),
            )
        }
    }
}

async fn get_pokemon_details(request: &Request, state: AppState, uri: &str) -> Response {
    // Extract the Pokemon ID or name from the URI
    let id_or_name = uri.strip_prefix("pokemon://id-").unwrap_or("");
    if id_or_name.is_empty() {
        return Response::new(
            request.id,
            serde_json::json!({
                "error": {
                    "code": -32600,
                    "message": "Pokemon ID or name is required (e.g., pokemon://id-1 or pokemon://id-pikachu)"
                }
            }),
        );
    }
    // Determine the cache key (always use ID for caching)
    let cache_key = if let Ok(id) = id_or_name.parse::<u32>() {
        id
    } else {
        let pokemon_list = state.pokemons.read().await;
        match pokemon_list
            .iter()
            .find(|p| p.name.eq_ignore_ascii_case(id_or_name))
        {
            Some(pokemon) => {
                // Extract ID from URL (e.g., "https://pokeapi.co/api/v2/pokemon/25/" -> "25")
                pokemon
                    .url
                    .trim_end_matches('/')
                    .rsplit('/')
                    .next()
                    .unwrap()
                    .parse::<u32>()
                    .unwrap()
            }
            None => {
                return Response::new(
                    request.id,
                    serde_json::json!({
                        "error": {
                            "code": -32002,
                            "message": format!("Pokemon '{}' not found in the list", id_or_name)
                        }
                    }),
                );
            }
        }
    };
    let cache = state.pokemon_details.read().await;
    if let Some(cached_details) = cache.get(&cache_key) {
        tracing::info!("Returning cached Pokemon details for ID '{}'", cache_key);
        Response::new(
            request.id,
            serde_json::json!({
                "contents": [{
                    "uri": uri,
                    "mimeType": "application/json",
                    "title": format!("Pokemon Details: {}", cached_details.name),
                    "description": format!("Detailed information about {} (ID: {})", cached_details.name, cached_details.id),
                    "text": serde_json::to_string_pretty(&cached_details).unwrap_or_default()
                }]
            }),
        )
    } else {
        // Fetch Pokemon details from the API
        match get_pokemon_detail(id_or_name).await {
            Ok(details) => {
                // Update the cache using the ID as key
                let mut cache = state.pokemon_details.write().await;
                cache.insert(cache_key, details.clone());
                tracing::info!("Cached Pokemon details for ID '{}'", cache_key);

                Response::new(
                    request.id,
                    serde_json::json!({
                        "contents": [{
                            "uri": uri,
                            "mimeType": "application/json",
                            "title": format!("Pokemon Details: {}", details.name),
                            "description": format!("Detailed information about {} (ID: {})", details.name, details.id),
                            "text": serde_json::to_string_pretty(&details).unwrap_or_default()
                        }]
                    }),
                )
            }
            Err(e) => {
                tracing::error!(
                    "Failed to fetch Pokemon details for '{}': {}",
                    id_or_name,
                    e
                );
                Response::new(
                    request.id,
                    serde_json::json!({
                        "error": {
                            "code": -32000,
                            "message": format!("Failed to fetch Pokemon details for '{}': {}", id_or_name, e)
                        }
                    }),
                )
            }
        }
    }
}

async fn list_pokemon_types(request: &Request) -> Response {
    // Fetch Pokemon types
    match get_all_pokemon_types().await {
        Ok(types) => Response::new(
            request.id,
            serde_json::json!({
                "contents": [{
                    "uri": "pokemon://types",
                    "mimeType": "application/json",
                    "title": "Pokemon Types",
                    "description": "List of all Pokemon types",
                    "text": serde_json::to_string_pretty(&types).unwrap_or_default()
                }]
            }),
        ),
        Err(e) => {
            tracing::error!("Failed to fetch Pokemon types: {}", e);
            Response::new(
                request.id,
                serde_json::json!({
                    "error": {
                        "code": -32000,
                        "message": format!("Failed to fetch Pokemon types: {}", e)
                    }
                }),
            )
        }
    }
}

async fn list_pokemons(request: &Request, state: &AppState) -> Response {
    // Return the list of all Pokemon from state
    let pokemon_list = state.pokemons.read().await;
    Response::new(
        request.id,
        serde_json::json!({
            "contents": [{
                "uri": "pokemon://list",
                "mimeType": "application/json",
                "title": "Pokemon List",
                "description": "List of all Pokemon",
                "text": serde_json::to_string_pretty(&*pokemon_list).unwrap_or_default()
            }]
        }),
    )
}
