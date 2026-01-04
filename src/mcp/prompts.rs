use crate::mcp::{Request, Response, not_found_error};

pub fn list_prompts(request: Request) -> Response {
    tracing::info!("Listing prompts with request: {:?}", request);

    Response::new(
        request.id,
        serde_json::json!({
            "prompts": [
                {
                    "name": "pokemon-counter",
                    "title": "pokemon-counter",
                    "description": "Count the number of Pokemon",
                }
            ]
        }),
    )
}

pub fn get_prompt(request: Request) -> Response {
    tracing::info!("Getting prompt with request: {:?}", request);

    let prompt_name = request.params["name"].as_str().unwrap_or("");
    let prompt = match prompt_name {
        "pokemon-counter" => {
            serde_json::json!({
                "description": "Count the number of Pokemon",
                "messages": [
                    {
                        "role": "user",
                        "content": {
                            "type": "text",
                            "text": "How many Pokemon are there in the list?"
                        }
                    }
                ]
            })
        }
        _ => {
            tracing::warn!("Unknown prompt name: {}", prompt_name);
            not_found_error(format!("Unknown prompt name: {}", prompt_name))
        }
    };

    Response::new(request.id, prompt)
}
