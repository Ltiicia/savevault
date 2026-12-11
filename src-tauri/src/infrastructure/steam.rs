use std::time::Duration;

use serde::Deserialize;

use crate::domain::models::SteamCoverMatch;

#[derive(Debug, Deserialize)]
struct SteamStoreSearchResponse {
    items: Option<Vec<SteamStoreSearchItem>>,
}

#[derive(Debug, Deserialize)]
struct SteamStoreSearchItem {
    id: u64,
    name: String,
}

pub async fn search_steam_covers(query: &str) -> Result<Vec<SteamCoverMatch>, String> {
    let trimmed_query = query.trim();
    if trimmed_query.is_empty() {
        return Err("Game title is required to search Steam covers".to_string());
    }

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .user_agent("SaveVault/0.1.0")
        .build()
        .map_err(|error| format!("Failed to initialize HTTP client: {error}"))?;

    let encoded_query = urlencoding::encode(trimmed_query);
    let request_url = format!(
        "https://store.steampowered.com/api/storesearch/?term={encoded_query}&l=english&cc=US"
    );

    let response = client
        .get(&request_url)
        .send()
        .await
        .map_err(|error| format!("Failed to query Steam storesearch API: {error}"))?;

    if !response.status().is_success() {
        return Err(format!(
            "Steam storesearch returned HTTP {}",
            response.status()
        ));
    }

    let payload: SteamStoreSearchResponse = response
        .json()
        .await
        .map_err(|error| format!("Failed to parse Steam storesearch JSON: {error}"))?;

    let matches = payload
        .items
        .unwrap_or_default()
        .into_iter()
        .take(5)
        .map(|item| SteamCoverMatch {
            app_id: item.id,
            name: item.name,
            cover_url: format!(
                "https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/{}/library_600x900.jpg",
                item.id
            ),
        })
        .collect();

    Ok(matches)
}
