use std::fs;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use chrono::{DateTime, Local, Utc};
use serde::Deserialize;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};
use tokio::process::Command;

use crate::domain::models::{
    GameEntry, RcloneHealthStatus, SyncProgressOperation, SyncProgressPayload, SyncStatus,
};
use crate::infrastructure::storage::resolve_local_backup_root;

#[derive(Debug, Clone, Copy)]
pub struct BatchProgressContext {
    pub current: usize,
    pub total: usize,
}

#[derive(Debug, Deserialize)]
struct RcloneLsJsonEntry {
    #[serde(rename = "ModTime")]
    mod_time: Option<String>,
    #[serde(rename = "IsDir")]
    is_dir: Option<bool>,
}

#[derive(Debug, Deserialize)]
struct RcloneJsonLogLine {
    stats: Option<RcloneStatsBlock>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RcloneStatsBlock {
    bytes: Option<u64>,
    total_bytes: Option<u64>,
    speed: Option<f64>,
    eta: Option<f64>,
    transferring: Option<Vec<RcloneTransferringItem>>,
}

#[derive(Debug, Deserialize)]
struct RcloneTransferringItem {
    name: Option<String>,
}

pub struct RcloneExecutionReport {
    pub status: SyncStatus,
    pub command_summary: String,
    pub output: String,
    pub error_message: Option<String>,
}

fn extract_remote_name(remote_base_path: &str) -> String {
    match remote_base_path.split_once(':') {
        Some((remote_name, _)) => format!("{remote_name}:"),
        None => format!("{remote_base_path}:"),
    }
}

fn build_remote_slot_path(
    remote_base_path: &str,
    remote_folder_name: &str,
    path_index: usize,
) -> String {
    let normalized_base = remote_base_path.trim_end_matches('/');
    format!("{normalized_base}/{remote_folder_name}/path_{path_index}")
}

fn build_remote_backup_slot_path(
    remote_base_path: &str,
    remote_folder_name: &str,
    timestamp_label: &str,
    path_index: usize,
) -> String {
    let normalized_base = remote_base_path.trim_end_matches('/');
    format!("{normalized_base}/_historico/{remote_folder_name}/{timestamp_label}/path_{path_index}")
}

#[cfg(target_os = "windows")]
fn configure_background_command(command: &mut Command) {
    command.creation_flags(0x08000000);
}

#[cfg(not(target_os = "windows"))]
fn configure_background_command(_command: &mut Command) {}

async fn run_rclone(arguments: &[String]) -> Result<(bool, String, String), String> {
    let mut command = Command::new("rclone");
    command.args(arguments);
    configure_background_command(&mut command);

    let output = command
        .output()
        .await
        .map_err(|error| format!("Failed to spawn rclone: {error}"))?;

    let stdout_text = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr_text = String::from_utf8_lossy(&output.stderr).to_string();
    Ok((output.status.success(), stdout_text, stderr_text))
}

fn parse_latest_mod_time(lsjson_output: &str) -> Option<DateTime<Utc>> {
    let entries: Vec<RcloneLsJsonEntry> = serde_json::from_str(lsjson_output).ok()?;
    let mut latest: Option<DateTime<Utc>> = None;

    for entry in entries {
        if entry.is_dir.unwrap_or(false) {
            continue;
        }
        let Some(raw_time) = entry.mod_time else {
            continue;
        };
        let Ok(parsed_time) = DateTime::parse_from_rfc3339(&raw_time) else {
            continue;
        };
        let utc_time = parsed_time.with_timezone(&Utc);
        let should_replace = match latest {
            Some(current_latest) => utc_time > current_latest,
            None => true,
        };
        if should_replace {
            latest = Some(utc_time);
        }
    }

    latest
}

fn has_any_files(lsjson_output: &str) -> bool {
    let Ok(entries) = serde_json::from_str::<Vec<RcloneLsJsonEntry>>(lsjson_output) else {
        return false;
    };
    entries
        .into_iter()
        .any(|entry| !entry.is_dir.unwrap_or(false))
}

fn copy_directory_recursive(source: &Path, destination: &Path) -> Result<(), String> {
    fs::create_dir_all(destination)
        .map_err(|error| format!("Failed to create backup dir {}: {error}", destination.display()))?;

    let entries = fs::read_dir(source)
        .map_err(|error| format!("Failed to read source dir {}: {error}", source.display()))?;

    for entry_result in entries {
        let entry = entry_result
            .map_err(|error| format!("Failed to iterate dir entry: {error}"))?;
        let entry_path = entry.path();
        let target_path = destination.join(entry.file_name());
        if entry_path.is_dir() {
            copy_directory_recursive(&entry_path, &target_path)?;
            continue;
        }
        fs::copy(&entry_path, &target_path).map_err(|error| {
            format!(
                "Failed to copy file {} to {}: {error}",
                entry_path.display(),
                target_path.display()
            )
        })?;
    }
    Ok(())
}

pub async fn check_rclone_health(remote_base_path: &str) -> RcloneHealthStatus {
    let remote_name = extract_remote_name(remote_base_path);
    let version_args = vec!["version".to_string()];
    let version_result = run_rclone(&version_args).await;

    let Ok((version_ok, version_stdout, version_stderr)) = version_result else {
        return RcloneHealthStatus {
            installed: false,
            remote_configured: false,
            remote_reachable: false,
            remote_name,
            version: None,
            message: "rclone binary was not found in PATH".to_string(),
        };
    };

    if !version_ok {
        return RcloneHealthStatus {
            installed: false,
            remote_configured: false,
            remote_reachable: false,
            remote_name,
            version: None,
            message: format!("rclone version failed: {}", version_stderr.trim()),
        };
    }

    let first_line = version_stdout
        .lines()
        .next()
        .map(|line| line.trim().to_string());

    let list_args = vec!["listremotes".to_string()];
    let Ok((list_ok, list_stdout, list_stderr)) = run_rclone(&list_args).await else {
        return RcloneHealthStatus {
            installed: true,
            remote_configured: false,
            remote_reachable: false,
            remote_name,
            version: first_line,
            message: "Failed to query configured rclone remotes".to_string(),
        };
    };

    if !list_ok {
        return RcloneHealthStatus {
            installed: true,
            remote_configured: false,
            remote_reachable: false,
            remote_name,
            version: first_line,
            message: list_stderr.trim().to_string(),
        };
    }

    let remote_configured = list_stdout
        .lines()
        .any(|line| line.trim().eq_ignore_ascii_case(&remote_name));

    if !remote_configured {
        return RcloneHealthStatus {
            installed: true,
            remote_configured: false,
            remote_reachable: false,
            remote_name: remote_name.clone(),
            version: first_line,
            message: format!("Remote '{remote_name}' is not configured in rclone"),
        };
    }

    let probe_args = vec!["lsd".to_string(), remote_name.clone()];
    let Ok((probe_ok, _, probe_stderr)) = run_rclone(&probe_args).await else {
        return RcloneHealthStatus {
            installed: true,
            remote_configured: true,
            remote_reachable: false,
            remote_name,
            version: first_line,
            message: "Failed to reach Google Drive remote".to_string(),
        };
    };

    if !probe_ok {
        return RcloneHealthStatus {
            installed: true,
            remote_configured: true,
            remote_reachable: false,
            remote_name,
            version: first_line,
            message: format!("Remote connection error: {}", probe_stderr.trim()),
        };
    }

    RcloneHealthStatus {
        installed: true,
        remote_configured: true,
        remote_reachable: true,
        remote_name: remote_name.clone(),
        version: first_line,
        message: format!("Connected to {remote_name}"),
    }
}

async fn check_single_path_status(
    local_path: &str,
    remote_slot: &str,
) -> (SyncStatus, String, Option<String>) {
    let path_ref = Path::new(local_path);
    if !path_ref.exists() || !path_ref.is_dir() {
        return (
            SyncStatus::Error,
            format!("Local folder not found: {local_path}"),
            Some(format!("Local save folder does not exist: {local_path}")),
        );
    }

    let remote_ls_args = vec![
        "lsjson".to_string(),
        "--recursive".to_string(),
        "--files-only".to_string(),
        remote_slot.to_string(),
    ];
    let remote_ls_result = run_rclone(&remote_ls_args).await;
    let Ok((remote_ok, remote_stdout, remote_stderr)) = remote_ls_result else {
        return (
            SyncStatus::Error,
            "rclone execution failed".to_string(),
            Some("Could not execute rclone lsjson on remote".to_string()),
        );
    };

    if !remote_ok || !has_any_files(&remote_stdout) {
        let lower_stderr = remote_stderr.to_lowercase();
        let is_missing_remote = !remote_ok
            && (lower_stderr.contains("directory not found")
                || lower_stderr.contains("not found")
                || lower_stderr.contains("object not found"));
        if is_missing_remote || (remote_ok && !has_any_files(&remote_stdout)) {
            return (
                SyncStatus::Untracked,
                format!("Remote path {remote_slot} has no backups yet"),
                None,
            );
        }
        return (
            SyncStatus::Error,
            remote_stderr.clone(),
            Some(format!("rclone lsjson error: {}", remote_stderr.trim())),
        );
    }

    let check_args = vec![
        "check".to_string(),
        local_path.to_string(),
        remote_slot.to_string(),
    ];
    let check_result = run_rclone(&check_args).await;
    let Ok((check_ok, check_stdout, check_stderr)) = check_result else {
        return (
            SyncStatus::Error,
            "rclone check failed to execute".to_string(),
            Some("Could not execute rclone check".to_string()),
        );
    };

    if check_ok {
        return (
            SyncStatus::Synced,
            format!("{check_stdout}\n{check_stderr}").trim().to_string(),
            None,
        );
    }

    let local_ls_args = vec![
        "lsjson".to_string(),
        "--recursive".to_string(),
        "--files-only".to_string(),
        local_path.to_string(),
    ];
    let local_ls_result = run_rclone(&local_ls_args).await;
    let Ok((local_ok, local_stdout, _)) = local_ls_result else {
        return (
            SyncStatus::Pending,
            format!("Differences detected by rclone check:\n{check_stderr}"),
            None,
        );
    };

    if !local_ok {
        return (
            SyncStatus::Pending,
            format!("Differences detected by rclone check:\n{check_stderr}"),
            None,
        );
    }

    let local_latest = parse_latest_mod_time(&local_stdout);
    let remote_latest = parse_latest_mod_time(&remote_stdout);

    let resolved_status = match (local_latest, remote_latest) {
        (Some(local_time), Some(remote_time)) if remote_time > local_time => SyncStatus::CloudNewer,
        (None, Some(_)) => SyncStatus::CloudNewer,
        _ => SyncStatus::Pending,
    };

    (
        resolved_status,
        format!("{check_stdout}\n{check_stderr}").trim().to_string(),
        None,
    )
}

pub async fn check_game_status(game: &GameEntry, remote_base_path: &str) -> RcloneExecutionReport {
    if game.save_paths.is_empty() {
        return RcloneExecutionReport {
            status: SyncStatus::Error,
            command_summary: "rclone check (no save paths configured)".to_string(),
            output: "Game has no configured save paths".to_string(),
            error_message: Some("No save paths configured for this game".to_string()),
        };
    }

    let mut path_statuses = Vec::with_capacity(game.save_paths.len());
    let mut combined_logs = Vec::with_capacity(game.save_paths.len());
    let mut first_error: Option<String> = None;

    for (index, local_path) in game.save_paths.iter().enumerate() {
        let remote_slot = build_remote_slot_path(remote_base_path, &game.remote_folder_name, index);
        let (slot_status, slot_output, slot_error) =
            check_single_path_status(local_path, &remote_slot).await;
        if first_error.is_none() {
            first_error = slot_error;
        }
        path_statuses.push(slot_status);
        combined_logs.push(format!("[path_{index}] {local_path} -> {remote_slot}\n{slot_output}"));
    }

    let aggregate_status = SyncStatus::most_severe(&path_statuses);
    let summary = format!(
        "rclone check {} ({} paths)",
        game.remote_folder_name,
        game.save_paths.len()
    );

    RcloneExecutionReport {
        status: aggregate_status,
        command_summary: summary,
        output: combined_logs.join("\n\n"),
        error_message: first_error,
    }
}

fn format_transfer_speed(bytes_per_second: f64) -> String {
    if !bytes_per_second.is_finite() || bytes_per_second <= 0.0 {
        return "0 B/s".to_string();
    }
    const KIB: f64 = 1024.0;
    const MIB: f64 = 1024.0 * 1024.0;
    const GIB: f64 = 1024.0 * 1024.0 * 1024.0;

    if bytes_per_second >= GIB {
        return format!("{:.1} GiB/s", bytes_per_second / GIB);
    }
    if bytes_per_second >= MIB {
        return format!("{:.1} MiB/s", bytes_per_second / MIB);
    }
    if bytes_per_second >= KIB {
        return format!("{:.1} KiB/s", bytes_per_second / KIB);
    }
    format!("{:.0} B/s", bytes_per_second)
}

fn format_eta_seconds(eta_seconds: Option<f64>) -> String {
    let Some(raw_seconds) = eta_seconds else {
        return "—".to_string();
    };
    if !raw_seconds.is_finite() || raw_seconds < 0.0 {
        return "—".to_string();
    }
    let total_seconds = raw_seconds.round() as u64;
    if total_seconds < 60 {
        return format!("{total_seconds}s");
    }
    let minutes = total_seconds / 60;
    let remaining_seconds = total_seconds % 60;
    if minutes < 60 {
        return format!("{minutes}m {remaining_seconds:02}s");
    }
    let hours = minutes / 60;
    let remaining_minutes = minutes % 60;
    format!("{hours}h {remaining_minutes:02}m")
}

fn compute_slot_percentage(
    slot_index: usize,
    total_slots: usize,
    transferred_bytes: u64,
    total_bytes: u64,
) -> u8 {
    if total_slots == 0 {
        return 100;
    }
    let slot_fraction = if total_bytes > 0 {
        (transferred_bytes as f64 / total_bytes as f64).clamp(0.0, 1.0)
    } else {
        0.5
    };
    let overall = ((slot_index as f64 + slot_fraction) / total_slots as f64) * 100.0;
    overall.round().clamp(0.0, 100.0) as u8
}

fn build_progress_from_stats(
    game: &GameEntry,
    operation: SyncProgressOperation,
    slot_index: usize,
    total_slots: usize,
    batch: Option<BatchProgressContext>,
    stats: RcloneStatsBlock,
) -> SyncProgressPayload {
    let transferred_bytes = stats.bytes.unwrap_or(0);
    let total_bytes = stats.total_bytes.unwrap_or(0);
    let current_file = stats
        .transferring
        .and_then(|items| items.into_iter().next())
        .and_then(|item| item.name);

    SyncProgressPayload {
        game_id: game.id.clone(),
        game_name: game.name.clone(),
        operation,
        percentage: compute_slot_percentage(slot_index, total_slots, transferred_bytes, total_bytes),
        transferred_bytes,
        total_bytes,
        speed_text: format_transfer_speed(stats.speed.unwrap_or(0.0)),
        eta_text: format_eta_seconds(stats.eta),
        current_file,
        batch_current: batch.map(|context| context.current),
        batch_total: batch.map(|context| context.total),
    }
}

async fn run_rclone_streaming<F>(
    arguments: &[String],
    mut on_stats: F,
) -> Result<(bool, String, String), String>
where
    F: FnMut(RcloneStatsBlock),
{
    let mut command = Command::new("rclone");
    command
        .args(arguments)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    configure_background_command(&mut command);

    let mut child = command
        .spawn()
        .map_err(|error| format!("Failed to spawn rclone: {error}"))?;

    let mut stdout_pipe = child
        .stdout
        .take()
        .ok_or_else(|| "Failed to capture rclone stdout".to_string())?;
    let stderr_pipe = child
        .stderr
        .take()
        .ok_or_else(|| "Failed to capture rclone stderr".to_string())?;

    let read_stdout_future = async {
        let mut stdout_buffer = String::new();
        let _ = stdout_pipe.read_to_string(&mut stdout_buffer).await;
        stdout_buffer
    };

    let read_stderr_future = async {
        let mut stderr_lines = Vec::new();
        let mut reader_lines = BufReader::new(stderr_pipe).lines();
        while let Ok(Some(line)) = reader_lines.next_line().await {
            if let Ok(parsed_line) = serde_json::from_str::<RcloneJsonLogLine>(&line) {
                if let Some(stats_block) = parsed_line.stats {
                    on_stats(stats_block);
                }
            }
            stderr_lines.push(line);
        }
        stderr_lines.join("\n")
    };

    let (stdout_text, stderr_text) = tokio::join!(read_stdout_future, read_stderr_future);
    let status = child
        .wait()
        .await
        .map_err(|error| format!("Failed waiting for rclone exit: {error}"))?;

    Ok((status.success(), stdout_text, stderr_text))
}

pub async fn sync_game_to_cloud<F>(
    game: &GameEntry,
    remote_base_path: &str,
    batch: Option<BatchProgressContext>,
    mut on_progress: F,
) -> RcloneExecutionReport
where
    F: FnMut(SyncProgressPayload),
{
    if game.save_paths.is_empty() {
        return RcloneExecutionReport {
            status: SyncStatus::Error,
            command_summary: "rclone copy (no paths)".to_string(),
            output: "No save paths configured".to_string(),
            error_message: Some("No save paths configured for this game".to_string()),
        };
    }

    let total_slots = game.save_paths.len();
    let timestamp_label = Local::now().format("%Y-%m-%d_%H-%M").to_string();
    let mut combined_logs = Vec::with_capacity(total_slots);

    for (index, local_path) in game.save_paths.iter().enumerate() {
        let path_ref = Path::new(local_path);
        if !path_ref.exists() || !path_ref.is_dir() {
            let message = format!("Local save folder does not exist: {local_path}");
            return RcloneExecutionReport {
                status: SyncStatus::Error,
                command_summary: format!("rclone copy {local_path}"),
                output: message.clone(),
                error_message: Some(message),
            };
        }

        let start_percentage = ((index as f64 / total_slots as f64) * 100.0)
            .round()
            .clamp(0.0, 100.0) as u8;
        on_progress(SyncProgressPayload {
            game_id: game.id.clone(),
            game_name: game.name.clone(),
            operation: SyncProgressOperation::Sync,
            percentage: start_percentage,
            transferred_bytes: 0,
            total_bytes: 0,
            speed_text: "0 B/s".to_string(),
            eta_text: "—".to_string(),
            current_file: None,
            batch_current: batch.map(|context| context.current),
            batch_total: batch.map(|context| context.total),
        });

        let remote_slot = build_remote_slot_path(remote_base_path, &game.remote_folder_name, index);
        let backup_slot = build_remote_backup_slot_path(
            remote_base_path,
            &game.remote_folder_name,
            &timestamp_label,
            index,
        );

        let args = vec![
            "copy".to_string(),
            local_path.to_string(),
            remote_slot.clone(),
            "--update".to_string(),
            format!("--backup-dir={backup_slot}"),
            "--stats".to_string(),
            "400ms".to_string(),
            "--use-json-log".to_string(),
            "-v".to_string(),
        ];

        let command_string = format!("rclone {}", args.join(" "));
        let result = run_rclone_streaming(&args, |stats| {
            let payload = build_progress_from_stats(
                game,
                SyncProgressOperation::Sync,
                index,
                total_slots,
                batch,
                stats,
            );
            on_progress(payload);
        })
        .await;

        let Ok((copy_ok, copy_stdout, copy_stderr)) = result else {
            let message = format!("Failed to spawn rclone copy for {local_path}");
            return RcloneExecutionReport {
                status: SyncStatus::Error,
                command_summary: command_string,
                output: message.clone(),
                error_message: Some(message),
            };
        };

        let slot_log = format!("$ {command_string}\n{copy_stdout}\n{copy_stderr}")
            .trim()
            .to_string();
        combined_logs.push(slot_log);

        if !copy_ok {
            return RcloneExecutionReport {
                status: SyncStatus::Error,
                command_summary: command_string,
                output: combined_logs.join("\n\n"),
                error_message: Some(format!("rclone copy failed: {}", copy_stderr.trim())),
            };
        }

        let completed_percentage = (((index + 1) as f64 / total_slots as f64) * 100.0)
            .round()
            .clamp(0.0, 100.0) as u8;
        on_progress(SyncProgressPayload {
            game_id: game.id.clone(),
            game_name: game.name.clone(),
            operation: SyncProgressOperation::Sync,
            percentage: completed_percentage,
            transferred_bytes: 0,
            total_bytes: 0,
            speed_text: "0 B/s".to_string(),
            eta_text: "0s".to_string(),
            current_file: None,
            batch_current: batch.map(|context| context.current),
            batch_total: batch.map(|context| context.total),
        });
    }

    RcloneExecutionReport {
        status: SyncStatus::Synced,
        command_summary: format!(
            "rclone copy {} ({} paths, --update --backup-dir)",
            game.remote_folder_name,
            total_slots
        ),
        output: combined_logs.join("\n\n"),
        error_message: None,
    }
}

pub async fn restore_game_from_cloud<F>(
    game: &GameEntry,
    remote_base_path: &str,
    mut on_progress: F,
) -> RcloneExecutionReport
where
    F: FnMut(SyncProgressPayload),
{
    if game.save_paths.is_empty() {
        return RcloneExecutionReport {
            status: SyncStatus::Error,
            command_summary: "rclone restore (no paths)".to_string(),
            output: "No save paths configured".to_string(),
            error_message: Some("No save paths configured for this game".to_string()),
        };
    }

    let backup_root = match resolve_local_backup_root() {
        Ok(root) => root,
        Err(error) => {
            return RcloneExecutionReport {
                status: SyncStatus::Error,
                command_summary: "local pre-restore backup".to_string(),
                output: error.clone(),
                error_message: Some(error),
            };
        }
    };

    let total_slots = game.save_paths.len();
    let timestamp_label = Local::now().format("%Y-%m-%d_%H-%M-%S").to_string();
    let game_backup_dir = backup_root
        .join(&game.remote_folder_name)
        .join(&timestamp_label);

    let mut combined_logs = Vec::with_capacity(total_slots);

    for (index, local_path) in game.save_paths.iter().enumerate() {
        let start_percentage = ((index as f64 / total_slots as f64) * 100.0)
            .round()
            .clamp(0.0, 100.0) as u8;
        on_progress(SyncProgressPayload {
            game_id: game.id.clone(),
            game_name: game.name.clone(),
            operation: SyncProgressOperation::Restore,
            percentage: start_percentage,
            transferred_bytes: 0,
            total_bytes: 0,
            speed_text: "0 B/s".to_string(),
            eta_text: "—".to_string(),
            current_file: Some("Criando backup local de segurança…".to_string()),
            batch_current: None,
            batch_total: None,
        });

        let local_dir = PathBuf::from(local_path);
        if local_dir.exists() && local_dir.is_dir() {
            let slot_backup_dir = game_backup_dir.join(format!("path_{index}"));
            let source_clone = local_dir.clone();
            let target_clone = slot_backup_dir.clone();
            let backup_task = tokio::task::spawn_blocking(move || {
                copy_directory_recursive(&source_clone, &target_clone)
            })
            .await;

            match backup_task {
                Ok(Ok(())) => {
                    combined_logs.push(format!(
                        "Created local safety backup at {}",
                        slot_backup_dir.display()
                    ));
                }
                Ok(Err(error)) => {
                    return RcloneExecutionReport {
                        status: SyncStatus::Error,
                        command_summary: "local pre-restore backup".to_string(),
                        output: error.clone(),
                        error_message: Some(error),
                    };
                }
                Err(join_error) => {
                    let message = format!("Local backup task panicked: {join_error}");
                    return RcloneExecutionReport {
                        status: SyncStatus::Error,
                        command_summary: "local pre-restore backup".to_string(),
                        output: message.clone(),
                        error_message: Some(message),
                    };
                }
            }
        } else if let Err(error) = fs::create_dir_all(&local_dir) {
            let message = format!("Failed to prepare target directory {local_path}: {error}");
            return RcloneExecutionReport {
                status: SyncStatus::Error,
                command_summary: "prepare restore directory".to_string(),
                output: message.clone(),
                error_message: Some(message),
            };
        }

        let remote_slot = build_remote_slot_path(remote_base_path, &game.remote_folder_name, index);
        let args = vec![
            "copy".to_string(),
            remote_slot.clone(),
            local_path.to_string(),
            "--stats".to_string(),
            "400ms".to_string(),
            "--use-json-log".to_string(),
            "-v".to_string(),
        ];

        let command_string = format!("rclone {}", args.join(" "));
        let result = run_rclone_streaming(&args, |stats| {
            let payload = build_progress_from_stats(
                game,
                SyncProgressOperation::Restore,
                index,
                total_slots,
                None,
                stats,
            );
            on_progress(payload);
        })
        .await;

        let Ok((restore_ok, restore_stdout, restore_stderr)) = result else {
            let message = format!("Failed to spawn rclone restore for {local_path}");
            return RcloneExecutionReport {
                status: SyncStatus::Error,
                command_summary: command_string,
                output: message.clone(),
                error_message: Some(message),
            };
        };

        combined_logs.push(
            format!("$ {command_string}\n{restore_stdout}\n{restore_stderr}")
                .trim()
                .to_string(),
        );

        if !restore_ok {
            return RcloneExecutionReport {
                status: SyncStatus::Error,
                command_summary: command_string,
                output: combined_logs.join("\n\n"),
                error_message: Some(format!("rclone restore failed: {}", restore_stderr.trim())),
            };
        }

        let completed_percentage = (((index + 1) as f64 / total_slots as f64) * 100.0)
            .round()
            .clamp(0.0, 100.0) as u8;
        on_progress(SyncProgressPayload {
            game_id: game.id.clone(),
            game_name: game.name.clone(),
            operation: SyncProgressOperation::Restore,
            percentage: completed_percentage,
            transferred_bytes: 0,
            total_bytes: 0,
            speed_text: "0 B/s".to_string(),
            eta_text: "0s".to_string(),
            current_file: None,
            batch_current: None,
            batch_total: None,
        });
    }

    RcloneExecutionReport {
        status: SyncStatus::Synced,
        command_summary: format!(
            "rclone copy (restore) {} ({} paths)",
            game.remote_folder_name,
            total_slots
        ),
        output: combined_logs.join("\n\n"),
        error_message: None,
    }
}
