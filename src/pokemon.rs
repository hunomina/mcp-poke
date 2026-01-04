use serde::{Deserialize, Serialize};

const TYPE_API: &str = "https://pokeapi.co/api/v2/type";
const POKEMON_API: &str = "https://pokeapi.co/api/v2/pokemon?limit=100000&offset=0";

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Type {
    pub name: String,
    pub url: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Pokemon {
    pub name: String,
    pub url: String,
    pub details: Option<PokemonDetail>,
}

#[derive(Debug, Serialize, Deserialize)]
struct TypeListResponse {
    count: u32,
    next: Option<String>,
    previous: Option<String>,
    results: Vec<Type>,
}

#[derive(Debug, Serialize, Deserialize)]
struct PokemonListResponse {
    count: u32,
    next: Option<String>,
    previous: Option<String>,
    results: Vec<Pokemon>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct NamedApiResource {
    pub name: String,
    pub url: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PokemonAbility {
    pub ability: NamedApiResource,
    pub is_hidden: bool,
    pub slot: u32,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Cries {
    pub latest: String,
    pub legacy: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GameIndex {
    pub game_index: u32,
    pub version: NamedApiResource,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct HeldItem {
    pub item: NamedApiResource,
    pub version_details: Vec<VersionDetail>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VersionDetail {
    pub rarity: u32,
    pub version: NamedApiResource,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MoveLearnMethod {
    pub level_learned_at: u32,
    pub move_learn_method: NamedApiResource,
    pub order: Option<u32>,
    pub version_group: NamedApiResource,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PokemonMove {
    #[serde(rename = "move")]
    pub move_data: NamedApiResource,
    pub version_group_details: Vec<MoveLearnMethod>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PastAbilityEntry {
    pub abilities: Vec<PokemonAbility>,
    pub generation: NamedApiResource,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TypeSlot {
    pub slot: u32,
    #[serde(rename = "type")]
    pub type_data: Type,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PastTypeEntry {
    pub generation: NamedApiResource,
    pub types: Vec<TypeSlot>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PokemonStat {
    pub base_stat: u32,
    pub effort: u32,
    pub stat: NamedApiResource,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PokemonDetail {
    pub id: u32,
    pub name: String,
    pub base_experience: Option<u32>,
    pub height: u32,
    pub weight: u32,
    pub order: i32,
    pub is_default: bool,
    pub location_area_encounters: String,
    pub abilities: Vec<PokemonAbility>,
    pub cries: Cries,
    pub forms: Vec<NamedApiResource>,
    pub game_indices: Vec<GameIndex>,
    pub held_items: Vec<HeldItem>,
    pub moves: Vec<PokemonMove>,
    pub past_abilities: Vec<PastAbilityEntry>,
    pub past_types: Vec<PastTypeEntry>,
    pub species: NamedApiResource,
    pub stats: Vec<PokemonStat>,
    pub types: Vec<TypeSlot>,
}

/// Fetches all Pokemon types
pub async fn get_all_pokemon_types() -> Result<Vec<Type>, reqwest::Error> {
    let client = reqwest::Client::new();
    let mut all_results = Vec::new();
    let mut next_url = Some(TYPE_API.to_string());

    while let Some(url) = next_url {
        let response = client
            .get(&url)
            .send()
            .await?
            .json::<TypeListResponse>()
            .await?;

        all_results.extend(response.results);
        next_url = response.next;
    }

    Ok(all_results)
}

/// Fetches all Pokemon
pub async fn get_all_pokemons() -> Result<Vec<Pokemon>, reqwest::Error> {
    let client = reqwest::Client::new();
    let mut all_results = Vec::new();
    let mut next_url = Some(POKEMON_API.to_string());

    while let Some(url) = next_url {
        let response = client
            .get(&url)
            .send()
            .await?
            .json::<PokemonListResponse>()
            .await?;

        all_results.extend(response.results);
        next_url = response.next;
    }

    Ok(all_results)
}

/// Fetches detailed Pokemon data by ID or name
pub async fn get_pokemon_detail(id_or_name: &str) -> Result<PokemonDetail, reqwest::Error> {
    let client = reqwest::Client::new();
    let url = format!("https://pokeapi.co/api/v2/pokemon/{}/", id_or_name);

    let response = client
        .get(&url)
        .send()
        .await?
        .json::<PokemonDetail>()
        .await?;

    Ok(response)
}
