pub mod prompts;
pub mod resources;
pub mod tools;

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Request {
    pub jsonrpc: String,
    #[serde(default)]
    pub id: Option<u64>,
    pub method: String,
    #[serde(default)]
    pub params: serde_json::Value,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Response {
    pub jsonrpc: String,
    pub id: Option<u64>,
    pub result: serde_json::Value,
}

impl Response {
    pub fn new(id: Option<u64>, result: serde_json::Value) -> Self {
        Response {
            jsonrpc: "2.0".to_string(),
            id,
            result,
        }
    }
}

pub fn not_found_error(error_message: String) -> serde_json::Value {
    serde_json::json!({
        "error": {
            "code": -32601,
            "message": error_message
        }
    })
}

pub fn initialize(request: Request) -> Response {
    tracing::info!("Initializing with request: {:?}", request);

    Response::new(
        request.id,
        serde_json::json!({
        "protocolVersion": "2025-06-18",
        "capabilities": {
            "resources": {
                "listChanged": false
            },
            "prompts": {
                "listChanged": false
            },
            "tools": {
                "listChanged": false
            }
        },
        "serverInfo": {
            "name": "MCP Pokemon",
            "description": "A custom MCP server implementation about Pokemon",
            "version": "0.1.0"
        }
        }),
    )
}
