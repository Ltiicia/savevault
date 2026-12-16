use chrono::Utc;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SyncStatus {
    Synced,
    Pending,
    CloudNewer,
    Untracked,
    Error,
}

impl SyncStatus {
    pub fn severity_rank(&self) -> u8 {
        match self {
            SyncStatus::Error => 5,
            SyncStatus::CloudNewer => 4,
            SyncStatus::Pending => 3,
            SyncStatus::Untracked => 2,
            SyncStatus::Synced => 1,
        }
    }

    pub fn most_severe(statuses: &[SyncStatus]) -> SyncStatus {
        let mut current_worst = SyncStatus::Synced;
        for candidate in statuses {
            if candidate.severity_rank() > current_worst.severity_rank() {
                current_worst = candidate.clone();
            }
        }
        current_worst
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameEntry {
    pub id: String,
    pub name: String,
    pub remote_folder_name: String,
    pub save_paths: Vec<String>,
    pub cover_url: Option<String>,
    pub auto_sync: bool,
    pub status: SyncStatus,
    pub last_synced_at: Option<String>,
    pub last_checked_at: Option<String>,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    pub auto_sync_enabled: bool,
    pub remote_base_path: String,
    pub games: Vec<GameEntry>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            auto_sync_enabled: true,
            remote_base_path: "gdrive:GameSaves".to_string(),
            games: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameInput {
    pub name: String,
    pub save_paths: Vec<String>,
    pub cover_url: Option<String>,
    pub auto_sync: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OperationLogEntry {
    pub id: String,
    pub timestamp: String,
    pub game_id: Option<String>,
    pub game_name: Option<String>,
    pub action: String,
    pub command: String,
    pub success: bool,
    pub output: String,
}

impl OperationLogEntry {
    pub fn create(
        game_id: Option<String>,
        game_name: Option<String>,
        action: &str,
        command: &str,
        success: bool,
        output: String,
    ) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            timestamp: Utc::now().to_rfc3339(),
            game_id,
            game_name,
            action: action.to_string(),
            command: command.to_string(),
            success,
            output,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RcloneHealthStatus {
    pub installed: bool,
    pub remote_configured: bool,
    pub remote_reachable: bool,
    pub remote_name: String,
    pub version: Option<String>,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LudusaviDiscoveredGame {
    pub name: String,
    pub save_paths: Vec<String>,
    pub already_tracked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LudusaviScanResult {
    pub available: bool,
    pub games: Vec<LudusaviDiscoveredGame>,
    pub raw_message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SteamCoverMatch {
    pub app_id: u64,
    pub name: String,
    pub cover_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SyncProgressOperation {
    Sync,
    Restore,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncProgressPayload {
    pub game_id: String,
    pub game_name: String,
    pub operation: SyncProgressOperation,
    pub percentage: u8,
    pub transferred_bytes: u64,
    pub total_bytes: u64,
    pub speed_text: String,
    pub eta_text: String,
    pub current_file: Option<String>,
    pub batch_current: Option<usize>,
    pub batch_total: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

impl<T> ApiResponse<T> {
    pub fn ok(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }

    pub fn err(message: impl Into<String>) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(message.into()),
        }
    }
}

pub fn sanitize_remote_folder_name(raw_name: &str) -> String {
    let mut sanitized = String::with_capacity(raw_name.len());
    let mut previous_was_underscore = false;

    for character in raw_name.trim().chars() {
        let is_valid = character.is_ascii_alphanumeric() || character == '-' || character == '_';
        if is_valid {
            sanitized.push(character);
            previous_was_underscore = false;
            continue;
        }
        if !previous_was_underscore {
            sanitized.push('_');
            previous_was_underscore = true;
        }
    }

    let trimmed = sanitized.trim_matches('_').to_string();
    if trimmed.is_empty() {
        return format!("game_{}", uuid::Uuid::new_v4().simple());
    }
    trimmed
}
