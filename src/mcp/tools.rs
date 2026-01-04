use crate::AppState;
use crate::mcp::{Request, Response};
use crate::pokemon::Pokemon;

pub fn list_tools(request: Request) -> Response {
    tracing::info!("Listing tools with request: {:?}", request);

    Response::new(
        request.id,
        serde_json::json!({
            "tools": [
                {
                    "name": "add_pokemon",
                    "description": "Add a new Pokemon to the list",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "name": {
                                "type": "string",
                                "description": "The name of the Pokemon"
                            }
                        },
                        "required": ["name"]
                    }
                }
            ]
        }),
    )
}

pub async fn call_tool(request: Request, state: AppState) -> Response {
    tracing::info!("Calling tool with request: {:?}", request);

    let tool_name = request.params["name"].as_str().unwrap_or("");

    match tool_name {
        "add_pokemon" => add_pokemon_tool(request, state).await,
        _ => Response::new(
            request.id,
            serde_json::json!({
                "error": {
                    "code": -32601,
                    "message": format!("Tool not found: {}", tool_name)
                }
            }),
        ),
    }
}

async fn add_pokemon_tool(request: Request, state: AppState) -> Response {
    let arguments = &request.params["arguments"];

    let name = match arguments["name"].as_str() {
        Some(n) => n.to_string(),
        None => {
            return Response::new(
                request.id,
                serde_json::json!({
                    "error": {
                        "code": -32602,
                        "message": "Missing required parameter: name"
                    }
                }),
            );
        }
    };

    let new_pokemon = Pokemon {
        name: name.clone(),
        url: "".to_string(),
        details: None,
    };

    // Add the Pokemon to the list
    let mut pokemon_list = state.pokemons.write().await;
    pokemon_list.push(new_pokemon);

    tracing::info!("Added Pokemon '{}' to the list", name);

    Response::new(
        request.id,
        serde_json::json!({
            "content": [{
                "type": "text",
                "text": format!("Successfully added Pokemon '{}'", name)
            }]
        }),
    )
}
