use reqwest::Client;
use serde::Deserialize;

use crate::error::AuthError;

const DEFAULT_STEAM_API_BASE: &str = "https://api.steampowered.com";

#[derive(Debug, Deserialize)]
struct PlayerSummaryEnvelope {
    response: Option<PlayerList>,
}

#[derive(Debug, Deserialize)]
struct PlayerList {
    players: Vec<PlayerEntry>,
}

#[derive(Debug, Deserialize)]
struct PlayerEntry {
    personaname: Option<String>,
}

#[derive(Debug, Deserialize)]
struct OwnedGamesEnvelope {
    response: Option<OwnedGamesBody>,
}

#[derive(Debug, Deserialize)]
struct OwnedGamesBody {
    games: Option<Vec<OwnedGameItem>>,
}

#[derive(Debug, Deserialize)]
struct OwnedGameItem {
    appid: u32,
    name: Option<String>,
}

pub async fn fetch_persona_name(
    client: &Client,
    base_url: Option<&str>,
    api_key: &str,
    steam_id64: &str,
) -> Result<Option<String>, AuthError> {
    let base = base_url
        .unwrap_or(DEFAULT_STEAM_API_BASE)
        .trim_end_matches('/');
    let url = format!("{base}/ISteamUser/GetPlayerSummaries/v0002/");
    let resp = client
        .get(url)
        .query(&[("key", api_key), ("steamids", steam_id64)])
        .send()
        .await?;
    if !resp.status().is_success() {
        return Ok(None);
    }
    let body: PlayerSummaryEnvelope = resp.json().await?;
    Ok(body
        .response
        .and_then(|r| r.players.into_iter().next())
        .and_then(|p| p.personaname))
}

pub async fn fetch_owned_games(
    client: &Client,
    base_url: Option<&str>,
    api_key: &str,
    steam_id64: &str,
) -> Result<Vec<(u32, Option<String>)>, AuthError> {
    let base = base_url
        .unwrap_or(DEFAULT_STEAM_API_BASE)
        .trim_end_matches('/');
    let url = format!("{base}/IPlayerService/GetOwnedGames/v0001/");
    let resp = client
        .get(url)
        .query(&[
            ("key", api_key),
            ("steamid", steam_id64),
            ("include_appinfo", "1"),
            ("include_played_free_games", "1"),
            ("format", "json"),
        ])
        .send()
        .await?;

    if !resp.status().is_success() {
        return Err(AuthError::Vault(format!(
            "Steam GetOwnedGames returned HTTP {}",
            resp.status().as_u16()
        )));
    }

    let body: OwnedGamesEnvelope = resp.json().await?;
    let games = body.response.and_then(|r| r.games).unwrap_or_default();
    Ok(games.into_iter().map(|g| (g.appid, g.name)).collect())
}
