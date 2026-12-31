use chrono::{DateTime, NaiveDateTime, TimeZone, Utc};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::{
    io::{Read, Write},
    path::PathBuf,
    process::{Child, ChildStdin, Command, Stdio},
    sync::{Arc, Mutex, OnceLock},
    thread,
    time::Duration,
};
use tauri::{AppHandle, Emitter, Manager, State};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

use crate::checksum::{checksum_file_path, hash_files, write_checksum_file, HashError};
use crate::debug_console::{debug_eprintln, DebugConsoleState};
use crate::debug_log::{debug_log, DebugLog};
use crate::job_finalization::{finalize_job, resolve_archive_path};
use crate::job_metadata::{BuildIdSource, DepotInfo, JobMetadataFile};
use crate::job_staging::{cleanup_staging_dir, create_job_dirs, generate_job_id};
use crate::manifest_preflight::{build_preflight_args, parse_preflight_output};
use crate::steam_api::fetch_app_info;
use crate::steamdb_api::fetch_build_date;
use crate::template_metadata::{TemplateChecksum, TemplateMetadata, TemplateMetadataState};
use crate::template_renderer::{profiles_use_checksums, write_template_files, TemplateProfile};
use crate::zip_runner::{
    calculate_7z_compression_args, filter_custom_args, CompressionLevel, run_7zip_blocking, SevenZipOutcome,
    SevenZipRunnerState,
};

/// Metadata for a download job, received from the frontend
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobMetadata {
    pub app_id: String,
    pub os: String,
    pub branch: String,
    /// Password for a password-protected beta branch. Forwarded to
    /// DepotDownloader as `-branchpassword` only when a non-public branch is set.
    #[serde(default)]
    pub branch_password: String,
    /// Advanced: download only these depots (empty = DepotDownloader's normal
    /// automatic selection).
    #[serde(default)]
    pub depot_ids: Vec<String>,
    /// Advanced: pinned manifest per entry in `depot_ids` (same order). Empty
    /// string for an entry means "current manifest for the branch".
    #[serde(default)]
    pub manifest_ids: Vec<String>,
    /// Advanced: build number the user typed for a pinned download. Wins over
    /// the automatic SteamDB match.
    #[serde(default)]
    pub build_id_override: String,
    /// Steam language code for language-specific depots (e.g. "english",
    /// "german", "schinese"). Empty means DepotDownloader's default (english).
    #[serde(default)]
    pub language: String,
    pub username: String,
    pub password: String,
    pub qr_enabled: bool,
    /// Set by the frontend on the final queue job when the user did not opt into
    /// saving credentials. Forwards `-clear-token` so DepotDownloader wipes the
    /// stored login token from disk after the queue completes.
    #[serde(default)]
    pub clear_token: bool,
    /// Compare the finished files to Steam's checksums before packing. A
    /// mismatch makes DepotDownloader exit with an error, which fails the job.
    #[serde(default)]
    pub verify_download: bool,
    /// Add steam_appid.txt to the game folder if the game doesn't come with one.
    #[serde(default)]
    pub add_appid_file: bool,
    #[serde(default)]
    pub skip_compression: bool,
    #[serde(default)]
    pub compression_password_enabled: bool,
    #[serde(default)]
    pub compression_password: String,
    #[serde(default)]
    pub custom_compression_args: String,
    /// 7-Zip volume size token (e.g. "100m", "4g") when the user enabled archive
    /// splitting. Empty means no split. Forwarded as `-v<size>`, which makes
    /// 7-Zip emit `archive.7z.001`, `.002`, … instead of a single file.
    #[serde(default)]
    pub split_volume_size: String,
    /// 7-Zip compression level; absent in older payloads, which means Ultra.
    #[serde(default)]
    pub compression_level: CompressionLevel,
    /// Verify the archive with `7z t` before deleting the uncompressed copy.
    #[serde(default)]
    pub test_archive: bool,
    /// Write `<archive>.sha256` next to the finished archive. Templates that
    /// show checksums turn this on for the job by themselves.
    #[serde(default)]
    pub create_checksum_file: bool,
    /// Global uploader handle (from the "Uploader name" setting). Injected into
    /// the `{{username}}` token for any profile that uses it. Empty when unset.
    #[serde(default)]
    pub uploader_name: String,
    /// Global upload date (from the "Upload date" setting), resolved by the
    /// frontend to either manual text or today's date. Injected into the
    /// `{{upload_date}}` token for any profile that uses it. Empty when unset.
    #[serde(default)]
    pub upload_date: String,
    /// Template profiles selected for generation, resolved by the frontend
    /// (built-in `standard`/`crew` plus any saved custom ones). Each yields its
    /// own `.txt` next to the output. Empty falls back to the default template.
    #[serde(default)]
    pub template_profiles: Vec<TemplateProfile>,
}

/// Internal state tracking the running job
struct RunningJobState {
    child: Option<Child>,
    stdin: Option<ChildStdin>,
    job_id: Option<String>,
    // Set once the download itself is running. Until then a job with no process
    // is only between steps and can still be cancelled.
    download_started: bool,
    // Where the running job downloads to, for the cleanup when it's cancelled
    staging_dir: Option<PathBuf>,
    build_datetime_utc: Option<DateTime<Utc>>,
    // Track per-depot timestamps and depot-manifest mappings during download
    depot_timestamps: std::collections::HashMap<String, DateTime<Utc>>,
    manifest_to_depot: std::collections::HashMap<String, String>,
    manifest_timestamps: std::collections::HashMap<String, DateTime<Utc>>, // manifest_id -> timestamp
    last_depot_mentioned: Option<String>,
    // Track depot names from preflight (depot_id -> depot_name)
    depot_names: std::collections::HashMap<String, String>,
    // Track depot dlcappids from DepotDownloader output (depot_id -> dlcappid)
    depot_dlcappids: std::collections::HashMap<String, String>,
    // Depots DepotDownloader skipped with "Depot N is not available from this
    // account" (the account doesn't own them; usually DLC).
    unavailable_depots: std::collections::HashSet<String>,
    // Depots DepotDownloader fell back to the public branch for because they
    // had no manifest on the requested branch ("Trying public branch" warning).
    branch_fallback_depots: std::collections::HashSet<String>,
    // Symbolic links DepotDownloader could not create (normal on Windows
    // without Developer Mode or administrator rights).
    failed_links: usize,
    // Join handles for log reader threads (to ensure all logs are parsed before metadata derivation)
    log_reader_threads: Option<(thread::JoinHandle<()>, thread::JoinHandle<()>)>,
    // Download-progress tracking. DepotDownloader announces every depot up front
    // with "Downloading depot <id> manifest" (phase 1), then downloads each in
    // turn printing "[progress]" byte counts and a "Depot <id> - Downloaded ..."
    // completion line (phase 2). See DownloadProgress.
    progress: DownloadProgress,
}

impl RunningJobState {
    /// Clears every per-job parse accumulator. MUST be the single reset used by
    /// job start, cancel, and cleanup: the previous ad-hoc per-site clearing
    /// drifted (e.g. `depot_names` was never cleared anywhere), letting depot
    /// names parsed from one job's output leak into the next job's metadata.
    fn reset_parse_state(&mut self) {
        self.build_datetime_utc = None;
        self.depot_timestamps.clear();
        self.manifest_to_depot.clear();
        self.manifest_timestamps.clear();
        self.depot_names.clear();
        self.depot_dlcappids.clear();
        self.branch_fallback_depots.clear();
        self.unavailable_depots.clear();
        self.failed_links = 0;
        self.last_depot_mentioned = None;
        self.progress.reset();
    }

    /// Takes over the state for a new job. The last job's staging folder has to
    /// be forgotten: a cancel before this job has its own would delete it.
    fn begin_job(&mut self, job_id: String) {
        self.reset_parse_state();
        self.download_started = false;
        self.staging_dir = None;
        self.job_id = Some(job_id);
    }

    /// Hands a freshly started DepotDownloader to the job that started it, or
    /// gives it back if that job was cancelled in the meantime.
    fn attach_child(&mut self, job_id: &str, child: Child) -> Result<(), Child> {
        if self.job_id.as_deref() != Some(job_id) {
            return Err(child);
        }
        self.child = Some(child);
        Ok(())
    }

    /// Why there's nothing to cancel, if there isn't.
    fn cancel_refusal(&self) -> Option<&'static str> {
        if self.child.is_some() {
            None
        } else if self.job_id.is_none() {
            Some("DepotDownloader is not running")
        } else if self.download_started {
            // Downloaded and now finalizing. (Compression is cancelled through
            // cancel_7zip; the frontend routes on the `compressing` status.)
            Some("Job is finalizing and cannot be cancelled at this stage.")
        } else {
            None
        }
    }
}

/// Whole-job download progress derived from DepotDownloader stdout.
#[derive(Default)]
struct DownloadProgress {
    /// Distinct depot IDs announced via "Downloading depot <id> manifest", in
    /// the order they were announced, which is the order Steam installs them.
    announced_depots: Vec<String>,
    /// Number of depots that printed their "Depot <id> - Downloaded ..." line.
    completed_depots: usize,
    /// Percent (0..=100) of the depot currently downloading.
    current_depot_percent: u8,
    /// Bytes done and total across all depots, from "[progress]" lines.
    job_bytes: Option<(u64, u64)>,
    /// Last (whole-job, depot) percents emitted, to avoid spamming identical
    /// events.
    last_emitted: Option<(u8, u8)>,
    /// Last emitted percent of the check after the download. None until it starts.
    verify_percent: Option<u8>,
}

/// Printed by our DepotDownloader fork under `-progress`, a few times a second.
/// These lines only drive the progress bars and are never shown in the console.
fn is_progress_line(line: &str) -> bool {
    line.starts_with("[progress] ") || line.starts_with("[verify] ")
}

/// `<done>/<total>` byte counts.
fn parse_byte_pair(field: &str) -> Option<(u64, u64)> {
    let (done, total) = field.split_once('/')?;
    Some((done.parse().ok()?, total.parse().ok()?))
}

/// `[progress] <depot> <done>/<total> <job done>/<job total>` to the depot and
/// whole-job byte pairs.
fn parse_progress_line(line: &str) -> Option<((u64, u64), (u64, u64))> {
    let mut fields = line.strip_prefix("[progress] ")?.split_whitespace().skip(1);
    Some((parse_byte_pair(fields.next()?)?, parse_byte_pair(fields.next()?)?))
}

/// `[verify] <done>/<total>`, printed under `-verify-download`, to a percent.
fn parse_verify_line(line: &str) -> Option<u8> {
    let bytes = parse_byte_pair(line.strip_prefix("[verify] ")?.trim())?;
    Some(byte_percent(bytes).unwrap_or(100))
}

/// Rounds down, so 100 always means finished. None when there is nothing to
/// download.
fn byte_percent((done, total): (u64, u64)) -> Option<u8> {
    if total == 0 {
        return None;
    }
    Some((u128::from(done) * 100 / u128::from(total)).min(100) as u8)
}

impl DownloadProgress {
    fn reset(&mut self) {
        self.announced_depots.clear();
        self.completed_depots = 0;
        self.current_depot_percent = 0;
        self.job_bytes = None;
        self.last_emitted = None;
        self.verify_percent = None;
    }

    /// Whole-job percent by bytes. Until the first byte counts arrive, completed
    /// depots count as 100 each, plus the in-flight depot's percent, divided by
    /// the total announced. Returns None until at least one depot has been
    /// announced (denominator unknown).
    fn job_percent(&self) -> Option<u8> {
        if let Some(percent) = self.job_bytes.and_then(byte_percent) {
            return Some(percent);
        }
        let total = self.announced_depots.len();
        if total == 0 {
            return None;
        }
        let numerator = self.completed_depots * 100 + self.current_depot_percent as usize;
        let pct = (numerator / total).min(100);
        Some(pct as u8)
    }

    /// Applies a single stdout line to the progress state. Returns true when the
    /// state changed (so the caller may emit), and a second flag that is true
    /// when the line marked a depot complete (so the caller always emits to
    /// advance the N/M counter even if the percent is unchanged). Pure: holds no
    /// AppHandle, so it is unit-testable.
    fn apply_line(&mut self, line: &str) -> (bool, bool) {
        if let Some((depot_bytes, job_bytes)) = parse_progress_line(line) {
            self.current_depot_percent = byte_percent(depot_bytes).unwrap_or(100);
            self.job_bytes = Some(job_bytes);
            return (true, false);
        }

        static MANIFEST_ANNOUNCE_RE: OnceLock<Regex> = OnceLock::new();
        static DEPOT_DONE_RE: OnceLock<Regex> = OnceLock::new();
        static PERCENT_RE: OnceLock<Regex> = OnceLock::new();

        let manifest_announce = MANIFEST_ANNOUNCE_RE.get_or_init(|| {
            Regex::new(r"(?i)Downloading\s+depot\s+(\d+)\s+manifest").unwrap()
        });
        let depot_done = DEPOT_DONE_RE.get_or_init(|| {
            Regex::new(r"(?i)Depot\s+(\d+)\s*[-–]\s*Downloaded\s+\d+\s+bytes").unwrap()
        });
        // Leading, optionally space-padded "NN.NN%" at the start of the line.
        let percent = PERCENT_RE
            .get_or_init(|| Regex::new(r"^\s*(\d{1,3})(?:\.\d+)?%").unwrap());

        if let Some(caps) = manifest_announce.captures(line) {
            // Phase 1: a depot was announced. Counts toward the denominator.
            let depot_id = caps.get(1).unwrap().as_str().to_string();
            if self.announced_depots.contains(&depot_id) {
                return (false, false);
            }
            self.announced_depots.push(depot_id);
            (true, false)
        } else if depot_done.captures(line).is_some() {
            // A depot finished. Bump completed and reset the in-flight percent so
            // the next depot starts its bar from 0. After the last one there is no
            // next depot, so its bar stays full.
            let total = self.announced_depots.len().max(1);
            if self.completed_depots < total {
                self.completed_depots += 1;
            }
            self.current_depot_percent = if self.completed_depots == total { 100 } else { 0 };
            (true, true)
        } else if self.job_bytes.is_some() {
            // Byte counts are more precise than the per-file percents below.
            (false, false)
        } else if let Some(caps) = percent.captures(line) {
            // Phase 2: per-file percent within the current depot.
            if let Ok(p) = caps.get(1).unwrap().as_str().parse::<u8>() {
                let p = p.min(100);
                if p != self.current_depot_percent {
                    self.current_depot_percent = p;
                    return (true, false);
                }
            }
            (false, false)
        } else {
            (false, false)
        }
    }
}

#[derive(Clone)]
pub struct DepotRunnerState {
    inner: Arc<Mutex<RunningJobState>>,
}

impl DepotRunnerState {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(RunningJobState {
                child: None,
                stdin: None,
                job_id: None,
                download_started: false,
                staging_dir: None,
                build_datetime_utc: None,
                depot_timestamps: std::collections::HashMap::new(),
                manifest_to_depot: std::collections::HashMap::new(),
                manifest_timestamps: std::collections::HashMap::new(),
                last_depot_mentioned: None,
                depot_names: std::collections::HashMap::new(),
                depot_dlcappids: std::collections::HashMap::new(),
                branch_fallback_depots: std::collections::HashSet::new(),
                unavailable_depots: std::collections::HashSet::new(),
                failed_links: 0,
                log_reader_threads: None,
                progress: DownloadProgress::default(),
            })),
        }
    }
}

impl DepotRunnerState {
    /// Kills the running DepotDownloader child (if any) and clears it from state.
    /// Safe to call when no child is running.
    pub fn kill_child(&self) {
        if let Ok(mut guard) = self.inner.lock() {
            if let Some(ref mut child) = guard.child {
                let _ = child.kill();
                let _ = child.wait();
            }
            guard.child = None;
        }
    }
}

impl Drop for DepotRunnerState {
    fn drop(&mut self) {
        self.kill_child();
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct StatusPayload {
    status: String,
    code: Option<i32>,
    job_id: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct LogPayload {
    stream: String,
    line: String,
    job_id: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ProgressPayload {
    /// Whole-job download percent (0..=100).
    job_percent: u8,
    /// Depots finished so far.
    completed_depots: usize,
    /// Total depots announced for this job.
    total_depots: usize,
    /// Percent of the depot currently downloading (0..=100).
    depot_percent: u8,
    job_id: String,
}

/// Determines the platform-specific subdirectory name for binaries
fn get_platform_subdir() -> &'static str {
    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    return "win-x64";

    #[cfg(all(target_os = "windows", target_arch = "aarch64"))]
    return "win-arm64";

    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    return "linux-x64";

    #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
    return "linux-arm64";

    #[cfg(all(target_os = "linux", target_arch = "arm"))]
    return "linux-arm";

    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
    return "macos-x64";

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    return "macos-arm64";

    #[cfg(not(any(
        all(target_os = "windows", target_arch = "x86_64"),
        all(target_os = "windows", target_arch = "aarch64"),
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "linux", target_arch = "aarch64"),
        all(target_os = "linux", target_arch = "arm"),
        all(target_os = "macos", target_arch = "x86_64"),
        all(target_os = "macos", target_arch = "aarch64")
    )))]
    return "unknown";
}

/// Strip the Windows extended-length path prefix (`\\?\`) that Tauri's path
/// resolver adds.  .NET executables crash when launched via `\\?\` paths
/// (CLR exception 0xE0434352), so we must use plain paths for sidecars.
pub(crate) fn strip_extended_length_prefix(path: PathBuf) -> PathBuf {
    #[cfg(windows)]
    {
        let s = path.to_string_lossy();
        if let Some(stripped) = s.strip_prefix(r"\\?\") {
            return PathBuf::from(stripped);
        }
    }
    path
}

pub fn resolve_depotdownloader_path(app_handle: &AppHandle) -> Result<PathBuf, String> {
    // Determine platform-specific binary name with extension
    #[cfg(windows)]
    let binary_name = "DepotDownloader.exe";
    #[cfg(not(windows))]
    let binary_name = "DepotDownloader";

    let platform_subdir = get_platform_subdir();

    // Use Tauri's path resolution with platform-specific subdirectory
    let sidecar_path = app_handle
        .path()
        .resolve(
            format!("binaries/{}/{}", platform_subdir, binary_name),
            tauri::path::BaseDirectory::Resource,
        )
        .map_err(|e| format!("Failed to resolve DepotDownloader sidecar: {}", e))?;

    // Strip \\?\ prefix that breaks .NET CLR startup
    let sidecar_path = strip_extended_length_prefix(sidecar_path);

    if !sidecar_path.exists() {
        return Err(format!(
            "DepotDownloader sidecar not found at {}",
            sidecar_path.display()
        ));
    }

    if !is_executable(&sidecar_path) {
        return Err(format!(
            "DepotDownloader sidecar is not executable at {}",
            sidecar_path.display()
        ));
    }

    Ok(sidecar_path)
}

fn is_numeric_id(s: &str) -> bool {
    !s.is_empty() && s.len() <= 20 && s.chars().all(|c| c.is_ascii_digit())
}

/// `-depot`/`-manifest` args for an advanced selection. DepotDownloader needs
/// either no -manifest at all or one per -depot, so when any manifest is
/// pinned, unpinned depots are left out of the pin list by splitting: this
/// returns an error instead, and the frontend requires a manifest for every
/// depot once any is given. Non-numeric IDs are rejected rather than passed on.
pub(crate) fn depot_selection_args(job: &JobMetadata) -> Result<Vec<String>, String> {
    let depots: Vec<&str> = job.depot_ids.iter().map(|d| d.trim()).filter(|d| !d.is_empty()).collect();
    if depots.is_empty() {
        return Ok(Vec::new());
    }
    if let Some(bad) = depots.iter().find(|d| !is_numeric_id(d)) {
        return Err(format!("Invalid depot ID: {bad}"));
    }
    let manifests: Vec<&str> = job.manifest_ids.iter().map(|m| m.trim()).collect();
    let pinned = manifests.iter().any(|m| !m.is_empty());
    if pinned {
        if manifests.len() != depots.len() || manifests.iter().any(|m| m.is_empty()) {
            return Err("When pinning a manifest, every selected depot needs one.".to_string());
        }
        if let Some(bad) = manifests.iter().find(|m| !is_numeric_id(m)) {
            return Err(format!("Invalid manifest ID: {bad}"));
        }
    }
    // One flag followed by all values: DepotDownloader ignores a repeated flag.
    let mut args = vec!["-depot".to_string()];
    args.extend(depots.iter().map(|d| d.to_string()));
    if pinned {
        args.push("-manifest".to_string());
        args.extend(manifests.iter().map(|m| m.to_string()));
    }
    Ok(args)
}

/// The label a pinned-manifest download is named with, and where it came from.
#[derive(Debug, PartialEq)]
struct PinnedBuildLabel {
    /// Goes into `<Game>.Build.<label>.<Platform>.<Branch>`.
    label: String,
    source: &'static str,
}

/// Picks the build label for a pinned download: a typed build number wins,
/// then the SteamDB build released right after the manifest was created, then
/// `Manifest<id>` so the name never claims a build it isn't.
fn resolve_pinned_build_id(
    typed: &str,
    manifest_created: Option<DateTime<Utc>>,
    history: impl FnOnce() -> Option<Vec<(String, DateTime<Utc>)>>,
    primary_manifest: Option<&str>,
) -> PinnedBuildLabel {
    let typed = typed.trim();
    if is_numeric_id(typed) {
        return PinnedBuildLabel { label: typed.to_string(), source: "entered build number" };
    }
    if let Some(created) = manifest_created {
        if let Some(found) = history()
            .and_then(|h| crate::steamdb_api::match_manifest_to_build(created, &h))
        {
            return PinnedBuildLabel { label: found, source: "matched on SteamDB by manifest date" };
        }
    }
    PinnedBuildLabel {
        label: format!("Manifest{}", primary_manifest.unwrap_or("Unknown")),
        source: "build number unknown; using the manifest ID",
    }
}

/// Steam language code to pass as `-language`, or `None` for the default
/// (english). Only lowercase ASCII letters are accepted, so a malformed value
/// can never inject a second argument.
pub(crate) fn language_arg(job: &JobMetadata) -> Option<String> {
    let lang = job.language.trim().to_ascii_lowercase();
    (!lang.is_empty() && lang != "english" && lang.chars().all(|c| c.is_ascii_lowercase()))
        .then_some(lang)
}

/// Maps OS selection string to DepotDownloader -os and -osarch arguments
fn map_os_selection(os: &str) -> (&'static str, &'static str) {
    match os {
        "Windows x64" => ("windows", "64"),
        "Windows x86" => ("windows", "32"),
        "Linux x64" => ("linux", "64"),
        "Linux x86" => ("linux", "32"),
        "Linux" => ("linux", "64"),
        "macOS x64" => ("macos", "64"),
        "macOS" => ("macos", "64"),
        _ => ("windows", "64"),
    }
}

/// Reads the real manifest ID for a depot from the on-disk manifest file.
///
/// DepotDownloader writes `{depot_id}_{manifest_id}.manifest` into the
/// `.DepotDownloader/` subdirectory of each depot's manifest directory. The
/// manifest directory itself is named after the build ID, so the filename is
/// the only on-disk source of the true manifest ID. Returns `None` if no
/// matching manifest file is found.
fn read_manifest_id_from_disk(manifest_dir: &std::path::Path, depot_id: &str) -> Option<String> {
    let dd_dir = manifest_dir.join(".DepotDownloader");
    let prefix = format!("{depot_id}_");

    for entry in std::fs::read_dir(&dd_dir).ok()?.flatten() {
        let file_name = entry.file_name();
        let name = file_name.to_string_lossy();
        if let Some(stem) = name.strip_suffix(".manifest") {
            if let Some(manifest_id) = stem.strip_prefix(&prefix) {
                return Some(manifest_id.to_string());
            }
        }
    }

    None
}

/// Sort key for depot directory names: numeric IDs in numeric order, anything
/// non-numeric after them (by name), so the order is stable across filesystems.
fn depot_sort_key(name: &str) -> (u64, String) {
    (name.parse::<u64>().unwrap_or(u64::MAX), name.to_string())
}

/// Chooses the primary (base-game) depot: the depot named after the game and
/// whose manifest feeds `{{primary_manifest_id}}`.
///
/// Preference, each tier taking the lowest depot ID (input is already sorted):
///   1. Not shared and not DLC (a DLC depot's `dlcappid` points at another app;
///      one equal to the job's own appid still counts as base game).
///   2. Not shared (DLC info missing or every non-shared depot is DLC).
///   3. Any depot (everything is shared, e.g. a redist-only download).
///
/// Returns an empty string only when `depots` is empty.
fn select_primary_depot(
    depots: &[DepotInfo],
    app_id: &str,
    is_shared: impl Fn(&str) -> bool,
) -> String {
    let is_dlc = |d: &DepotInfo| d.dlcappid.as_deref().is_some_and(|id| id != app_id);
    depots
        .iter()
        .find(|d| !is_shared(&d.depot_id) && !is_dlc(d))
        .or_else(|| depots.iter().find(|d| !is_shared(&d.depot_id)))
        .or_else(|| depots.first())
        .map(|d| d.depot_id.clone())
        .unwrap_or_default()
}

/// Everything [`resolve_depot_name`] needs to know about one depot.
struct DepotNameInputs<'a> {
    depot_id: &'a str,
    is_primary: bool,
    /// Owner appid when this is a shared/redist depot.
    shared_owner: Option<&'a str>,
    dlcappid: Option<&'a str>,
    /// Name DepotDownloader printed for the depot (`Processing depot N "name"`).
    parsed_name: Option<&'a str>,
    game_name: &'a str,
}

/// Picks a depot's display name. The goal is a real app name wherever possible;
/// a bare `depot_<id>` is a genuine last resort.
///
///   1. Primary depot             -> the game's own name
///   2. Shared/redist depot        -> the owner app's real name (e.g. 228989 ->
///      "Steamworks Common Redistributables")
///   3. DLC depot (has dlcappid)   -> that DLC app's real name
///   4. Name DepotDownloader printed, unless it's just the game's name echoed
///      onto a non-primary depot. The fork falls back to "<app name> - <os>"
///      for depots without their own name, so a redist printed as
///      "Crimson Desert Enhanced - windows" is rejected too, not only an exact
///      "Crimson Desert Enhanced".
///   5. `depot_<id>`
///
/// `resolve_app_name` looks up an app's name (network, best-effort); `None`
/// degrades to the next rule. Pure apart from that callback, so it's testable.
fn resolve_depot_name(
    inputs: &DepotNameInputs,
    resolve_app_name: &mut dyn FnMut(&str) -> Option<String>,
) -> String {
    if inputs.is_primary {
        return inputs.game_name.to_string();
    }
    if let Some(name) = inputs.shared_owner.and_then(&mut *resolve_app_name) {
        return name;
    }
    if let Some(name) = inputs.dlcappid.and_then(&mut *resolve_app_name) {
        return name;
    }
    if let Some(name) = inputs.parsed_name {
        if !is_game_name_echo(name, inputs.game_name) {
            return name.to_string();
        }
    }
    format!("depot_{}", inputs.depot_id)
}

/// True when `name` is the game's own name, bare or with the fork's
/// " - <oslist>" suffix (e.g. "Game - windows", "Game - windows,linux").
fn is_game_name_echo(name: &str, game_name: &str) -> bool {
    if name == game_name {
        return true;
    }
    name.strip_prefix(game_name)
        .and_then(|rest| rest.strip_prefix(" - "))
        .is_some_and(|os| {
            !os.is_empty()
                && os
                    .split(',')
                    .all(|part| matches!(part.trim(), "windows" | "macos" | "linux"))
        })
}

/// Derives metadata from downloaded content (for QR auth case where preflight was skipped)
fn derive_metadata_from_download(
    app_handle: &AppHandle,
    job: &JobMetadata,
    job_id: &str,
    staging_dir: &std::path::Path,
) -> Result<(), String> {
    use std::fs;

    // Fetch game name (and store metadata for the crew template preset) from
    // the Steam store API. The store returns success=false for delisted,
    // unreleased or otherwise storeless apps (and 429s under rate limiting), so
    // fall back to the appinfo name from api.steamcmd.net before resorting to
    // the bare app_<id> placeholder. Description/website stay best-effort.
    let (game_name, game_description, website) = match fetch_app_info(&job.app_id) {
        Ok(info) => (info.name, info.short_description, info.website),
        Err(err) => {
            debug_eprintln!("[STEAM] Store lookup failed for {}: {}", job.app_id, err);
            let name = crate::steamcmd_api::fetch_app_name(&job.app_id)
                .unwrap_or_else(|| format!("app_{}", job.app_id));
            (name, String::new(), None)
        }
    };

    let depots_dir = staging_dir.join("depots");
    let mut depots = Vec::new();
    let mut build_id = String::new();

    // Scan depots in numeric ID order. read_dir order is filesystem-dependent,
    // and both the build ID (first manifest dir) and the depot list order (which
    // feeds the .acf and templates) used to depend on it.
    let mut depot_entries: Vec<_> = fs::read_dir(&depots_dir)
        .map_err(|e| format!("Failed to read depots directory: {}", e))?
        .collect::<Result<_, _>>()
        .map_err(|e| format!("Failed to read depot entry: {}", e))?;
    depot_entries.sort_by_key(|entry| depot_sort_key(&entry.file_name().to_string_lossy()));

    for entry in depot_entries {
        let depot_path = entry.path();

        if !depot_path.is_dir() {
            continue;
        }

        let depot_id = entry.file_name().to_string_lossy().to_string();

        // Skip .DepotDownloader directory
        if depot_id == ".DepotDownloader" {
            continue;
        }

        // Find manifest directory
        let manifest_dirs: Vec<_> = fs::read_dir(&depot_path)
            .map_err(|e| format!("Failed to read depot {}: {}", depot_id, e))?
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_dir())
            .collect();

        if let Some(manifest_entry) = manifest_dirs.first() {
            // The manifest subdirectory is named after the build ID, not the
            // manifest ID. Use it as the build ID...
            let manifest_dir = manifest_entry.path();
            if build_id.is_empty() {
                build_id = manifest_entry.file_name().to_string_lossy().to_string();
            }

            // ...but read the real per-depot manifest ID from the on-disk
            // {depot_id}_{manifest_id}.manifest file that DepotDownloader writes
            // into the manifest dir's .DepotDownloader/ subdirectory. This is the
            // authoritative source (the same one .acf generation uses) and does
            // not depend on parsing DepotDownloader's stdout, which is unreliable
            // for QR-auth downloads.
            let manifest_id = read_manifest_id_from_disk(&manifest_dir, &depot_id)
                .unwrap_or_else(|| build_id.clone());

            depots.push(DepotInfo {
                depot_id: depot_id.clone(),
                depot_name: format!("depot_{}", depot_id), // Fallback name - will be enhanced below
                manifest_id,
                manifest_id_used: None,
                dlcappid: None, // Best-effort enrichment below
            });
        }
    }

    if depots.is_empty() {
        return Err("No depots found in download".to_string());
    }

    // Retrieve parsed manifest-to-depot mappings, depot names, and dlcappids from download log output
    let (parsed_manifest_to_depot, preflight_depot_names, parsed_dlcappids, depot_order) = {
        app_handle
            .state::<DepotRunnerState>()
            .inner
            .lock()
            .ok()
            .map(|guard| {
                (
                    guard.manifest_to_depot.clone(),
                    guard.depot_names.clone(),
                    guard.depot_dlcappids.clone(),
                    guard.progress.announced_depots.clone(),
                )
            })
            .unwrap_or_default()
    };

    // Build reverse lookup: depot_id -> manifest_id from the parsed log output
    let depot_to_manifest: std::collections::HashMap<String, String> = parsed_manifest_to_depot
        .iter()
        .map(|(manifest_id, depot_id)| (depot_id.clone(), manifest_id.clone()))
        .collect();

    // Fallback only: if reading the manifest ID from disk failed above (so it
    // still holds the build ID), try the IDs parsed from DepotDownloader's
    // stdout. The on-disk .manifest filename is the primary, more reliable
    // source, so this never overwrites a value already recovered from disk.
    for depot in &mut depots {
        if depot.manifest_id == build_id {
            if let Some(real_manifest_id) = depot_to_manifest.get(&depot.depot_id) {
                depot.manifest_id = real_manifest_id.clone();
            }
        }
    }

    // Enrich depots with their dlcappid BEFORE naming, since DLC depots are named
    // after their DLC app.
    // Primary source: parsed from DepotDownloader stdout (authoritative, from Steam PICS data).
    // Fallback: api.steamcmd.net (community-run mirror).
    for depot in &mut depots {
        if let Some(dlcappid) = parsed_dlcappids.get(&depot.depot_id) {
            depot.dlcappid = Some(dlcappid.clone());
        }
    }
    let any_missing_dlcappid = depots.iter().any(|d| d.dlcappid.is_none());
    if any_missing_dlcappid {
        let dlcappids = crate::steamcmd_api::fetch_depot_dlcappids(&job.app_id);
        for depot in &mut depots {
            if depot.dlcappid.is_none() {
                if let Some(dlcappid) = dlcappids.get(&depot.depot_id) {
                    depot.dlcappid = Some(dlcappid.clone());
                }
            }
        }
    }

    // Resolve depot display names. The goal is that a depot is named after a real
    // app as much as possible; a bare `depot_<id>` is a genuine last resort.
    //
    // Priority:
    //   1. Primary depot          -> the game's own name
    //   2. Shared/redist depot     -> the OWNER app's real name (e.g. 228989/228990
    //      -> "Steamworks Common Redistributables"). Detected data-drivenly via
    //      appinfo `sharedinstall`/`depotfromapp`, with the hardcoded
    //      `is_shared_depot` list as an offline fallback.
    //   3. DLC depot (has dlcappid) -> that DLC app's real name
    //   4. Parsed name from DepotDownloader stdout -- but ONLY when it is not just
    //      the app's own name echoed onto a non-primary depot (that echo is what
    //      mislabeled the redist depots as the game name).
    //   5. `depot_<id>` -- last resort, when no app/name signal exists at all.
    //
    // All network lookups are cached and best-effort: a failure silently degrades
    // to the next-lower-priority source and never fails the job.
    use crate::shared_depots::{get_shared_depot_owner, is_shared_depot};

    // Data-driven shared-depot ownership from appinfo, unioned with the hardcoded
    // list so known redists still resolve offline.
    let shared_owners = crate::steamcmd_api::fetch_shared_depots(&job.app_id);

    // Pick the primary (base-game) depot now that DLC and shared-depot info is
    // known. It used to be "first non-shared depot in read_dir order", so a DLC
    // depot listed first got the game's name and drove {{primary_manifest_id}}.
    let primary_depot_id = select_primary_depot(&depots, &job.app_id, |id| {
        is_shared_depot(id) || shared_owners.contains_key(id)
    });

    // Resolve (and cache locally) an owner/DLC app's real name.
    let mut app_name_cache: std::collections::HashMap<String, Option<String>> =
        std::collections::HashMap::new();
    let mut resolve_app_name = |owner_appid: &str| -> Option<String> {
        if let Some(cached) = app_name_cache.get(owner_appid) {
            return cached.clone();
        }
        let name = crate::steamcmd_api::fetch_app_name(owner_appid);
        app_name_cache.insert(owner_appid.to_string(), name.clone());
        name
    };

    for depot in &mut depots {
        let shared_owner = shared_owners.get(&depot.depot_id).cloned().or_else(|| {
            is_shared_depot(&depot.depot_id)
                .then(|| get_shared_depot_owner(&depot.depot_id).to_string())
        });
        depot.depot_name = resolve_depot_name(
            &DepotNameInputs {
                depot_id: &depot.depot_id,
                is_primary: depot.depot_id == primary_depot_id,
                shared_owner: shared_owner.as_deref(),
                dlcappid: depot.dlcappid.as_deref(),
                parsed_name: preflight_depot_names.get(&depot.depot_id).map(String::as_str),
                game_name: &game_name,
            },
            &mut resolve_app_name,
        );
    }

    // Normalize branch name (capitalize first letter)
    let branch_normalized = capitalize_first(&job.branch);

    // Normalize platform using the same logic as metadata_resolver
    let platform_normalized = map_platform_for_output(&job.os);

    // Get build timestamp - PRIMARY: SteamDB API, FALLBACK: manifest timestamps
    // Find the primary depot's manifest ID first
    let primary_manifest_id = depots
        .iter()
        .find(|d| d.depot_id == primary_depot_id)
        .map(|d| d.manifest_id.clone());

    // PRIMARY: Query SteamDB for build release date
    let mut build_datetime_utc = match fetch_build_date(&job.app_id, Some(&build_id)) {
        Ok(timestamp) => {
            debug_eprintln!("[STEAMDB] Got build date for app {}: {}", job.app_id, timestamp);
            Some(timestamp)
        }
        Err(err) => {
            debug_eprintln!("[STEAMDB] Failed to get build date: {}", err);
            None
        }
    };

    // FALLBACK: Use manifest timestamps from download if SteamDB failed
    if build_datetime_utc.is_none() {
        let state_handle = app_handle.state::<DepotRunnerState>().inner.clone();
        build_datetime_utc = state_handle.lock().ok().and_then(|guard| {
            // Try timeupdated if captured from DepotDownloader output
            if let Some(ts) = guard.build_datetime_utc {
                return Some(ts);
            }

            // Try manifest timestamp for primary depot
            if let Some(ref manifest_id) = primary_manifest_id {
                if let Some(ts) = guard.manifest_timestamps.get(manifest_id) {
                    return Some(*ts);
                }
            }

            // Try depot timestamps
            if let Some(ts) = guard.depot_timestamps.get(&primary_depot_id) {
                return Some(*ts);
            }

            None
        });
    }

    // Pinned (older) manifests: DepotDownloader names every depot dir after
    // the branch's CURRENT build, so build_id above would label an old
    // download with today's build. Resolve the real one: typed override ->
    // SteamDB match on the primary manifest's creation date -> manifest ID.
    if job.manifest_ids.iter().any(|m| !m.trim().is_empty()) {
        let primary_manifest_created = primary_manifest_id.as_ref().and_then(|m| {
            app_handle
                .state::<DepotRunnerState>()
                .inner
                .lock()
                .ok()
                .and_then(|g| g.manifest_timestamps.get(m).copied())
        });
        let resolved = resolve_pinned_build_id(
            &job.build_id_override,
            primary_manifest_created,
            || crate::steamdb_api::fetch_build_history(&job.app_id).ok(),
            primary_manifest_id.as_deref(),
        );
        emit_log(
            app_handle,
            "system",
            &format!("Pinned manifest download: labelled as {} ({}).", resolved.label, resolved.source),
            job_id,
        );
        build_id = resolved.label;
        // The real release date is unknown for an unmatched pin; prefer the
        // manifest's own timestamp over the current build's SteamDB date.
        if let Some(created) = primary_manifest_created {
            build_datetime_utc = Some(created);
        }
    }

    // Create job metadata
    let mut job_metadata = JobMetadataFile::new(
        job_id.to_string(),
        job.app_id.clone(),
        branch_normalized,
        platform_normalized,
        primary_depot_id,
        game_name,
        build_id,
        BuildIdSource::PrimaryManifestId, // We're using manifest ID since we don't have app-level BuildId
        build_datetime_utc,
        depots,
    );
    job_metadata.game_description = game_description;
    job_metadata.website = website;
    job_metadata.depot_order = depot_order;
    // Best-effort: Steam's canonical install-folder name (config.installdir).
    // When available this is used verbatim as the merged depot folder name in
    // finalization; otherwise finalization falls back to the depot/game name.
    job_metadata.install_dir = crate::steamcmd_api::fetch_install_dir(&job.app_id);

    // A pinned manifest is deliberately old; comparing it to the current build
    // would only produce a bogus "old build" warning.
    if !job.manifest_ids.iter().any(|m| !m.trim().is_empty()) {
        check_downloaded_build_is_current(app_handle, job, job_id, &job_metadata.build_id);
    }

    // Write job.json
    job_metadata.write_to_dir(staging_dir)?;

    emit_log(
        app_handle,
        "system",
        "Metadata derived from download output",
        job_id,
    );

    Ok(())
}

/// Extracts the depot ID from DepotDownloader's branch-fallback warning:
/// `Warning: Depot 123 does not have branch named "beta". Trying public branch.`
fn parse_branch_fallback(line: &str) -> Option<String> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        Regex::new(r#"Depot\s+(\d+)\s+does not have branch named\s+"[^"]*"\.\s*Trying\s+\S+\s+branch"#)
            .unwrap()
    });
    re.captures(line).map(|c| c[1].to_string())
}

/// Extracts the count from DepotDownloader's
/// `Warning: 6 symbolic links could not be created, so those files are ...`
fn parse_failed_links(line: &str) -> Option<usize> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        Regex::new(r"^Warning: (\d+) symbolic links could not be created").unwrap()
    });
    re.captures(line)?[1].parse().ok()
}

fn failed_links_warning(count: usize, on_windows: bool) -> String {
    let mut text = format!(
        "WARNING: {count} shortcut file(s) (symbolic links) in this game could not be created. \
         They are empty or missing in this package, so the game may not work."
    );
    if on_windows {
        text.push_str(
            " Windows only allows them with Developer Mode turned on or when OmniPacker is run \
             as administrator. Do either one, then download the game again.",
        );
    }
    text
}

/// Payload for `dd:failed_links`, shown as a warning on the job card.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct FailedLinksPayload {
    job_id: String,
    count: usize,
}

/// Extracts the depot ID from `Depot 4783050 is not available from this account.`
fn parse_unavailable_depot(line: &str) -> Option<String> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        Regex::new(r"Depot\s+(\d+)\s+is not available from this account").unwrap()
    });
    re.captures(line).map(|c| c[1].to_string())
}

/// Why a listed DLC did or didn't end up in the package.
#[derive(Debug, Clone, Copy, PartialEq)]
enum DlcOutcome {
    /// At least one of its depots was downloaded.
    Included,
    /// It has depots for this OS, but they weren't downloaded: the account
    /// doesn't own it (DD says "not available from this account").
    NotOwned,
    /// It has depots, just none for the selected OS.
    OtherPlatform,
    /// No depots at all: an unlock-only DLC with no files to pack.
    NoFiles,
}

#[derive(Debug, Clone, PartialEq)]
struct DlcStatus {
    dlc_appid: String,
    outcome: DlcOutcome,
}

/// Classifies every DLC of the app. DLC come from `listofdlc` plus any
/// dlcappid seen on a depot (some content DLC aren't in listofdlc, e.g.
/// Crimson Desert's 4783050). `steam_os` is DepotDownloader's -os value.
fn classify_dlc(
    catalog: &crate::steamcmd_api::DlcCatalog,
    downloaded_depots: &[String],
    steam_os: &str,
) -> Vec<DlcStatus> {
    let mut dlc_ids: Vec<String> = catalog.dlc_appids.clone();
    let mut extra: Vec<String> = catalog
        .depot_dlc
        .values()
        .filter(|id| !dlc_ids.contains(id))
        .cloned()
        .collect();
    extra.sort_by_key(|id| depot_sort_key(id));
    extra.dedup();
    dlc_ids.extend(extra);

    let for_os = |depot: &str| {
        catalog
            .depot_oslist
            .get(depot)
            .is_none_or(|os| os.split(',').any(|o| o.trim().eq_ignore_ascii_case(steam_os)))
    };

    dlc_ids
        .into_iter()
        .map(|dlc| {
            let depots: Vec<&String> = catalog
                .depot_dlc
                .iter()
                .filter(|(_, owner)| **owner == dlc)
                .map(|(depot, _)| depot)
                .collect();
            let outcome = if depots.is_empty() {
                DlcOutcome::NoFiles
            } else if depots.iter().any(|d| downloaded_depots.contains(d)) {
                DlcOutcome::Included
            } else if !depots.iter().any(|d| for_os(d)) {
                DlcOutcome::OtherPlatform
            } else {
                DlcOutcome::NotOwned
            };
            DlcStatus { dlc_appid: dlc, outcome }
        })
        .collect()
}

/// Logs a per-DLC report after download so "my DLC wasn't packed" has a
/// visible answer. Best-effort: silent when the app has no DLC or the catalog
/// lookup fails.
fn report_dlc_status(
    app_handle: &AppHandle,
    job: &JobMetadata,
    job_id: &str,
    downloaded_depots: &[String],
    unavailable_depots: &std::collections::HashSet<String>,
) {
    // With a hand-picked depot list, un-picked DLC weren't skipped for
    // ownership; reporting them as "not owned" would be wrong.
    if job.depot_ids.iter().any(|d| !d.trim().is_empty()) {
        return;
    }
    let Some(catalog) = crate::steamcmd_api::fetch_dlc_catalog(&job.app_id) else {
        return;
    };
    let statuses = classify_dlc(&catalog, downloaded_depots, map_os_selection(&job.os).0);
    if statuses.is_empty() {
        return;
    }

    let count = |o: DlcOutcome| statuses.iter().filter(|s| s.outcome == o).count();
    emit_log(
        app_handle,
        "system",
        &format!(
            "DLC: {} included, {} not owned by this account, {} not for this OS, {} with no files to pack.",
            count(DlcOutcome::Included),
            count(DlcOutcome::NotOwned),
            count(DlcOutcome::OtherPlatform),
            count(DlcOutcome::NoFiles),
        ),
        job_id,
    );
    for status in &statuses {
        let name = crate::steamcmd_api::fetch_app_name(&status.dlc_appid)
            .unwrap_or_else(|| format!("DLC {}", status.dlc_appid));
        let label = match status.outcome {
            DlcOutcome::Included => "included",
            DlcOutcome::NotOwned => "NOT INCLUDED - this account doesn't own it",
            DlcOutcome::OtherPlatform => "not included - no files for this OS",
            DlcOutcome::NoFiles => "nothing to pack - unlock only, no files",
        };
        emit_log(
            app_handle,
            "system",
            &format!("  {} ({}): {}", name, status.dlc_appid, label),
            job_id,
        );
    }
    if !unavailable_depots.is_empty() {
        let mut ids: Vec<&String> = unavailable_depots.iter().collect();
        ids.sort_by_key(|d| depot_sort_key(d));
        let ids: Vec<&str> = ids.iter().map(|s| s.as_str()).collect();
        emit_log(
            app_handle,
            "system",
            &format!("  Depots skipped as not owned by this account: {}", ids.join(", ")),
            job_id,
        );
    }
}

/// How the requested branch was actually delivered.
#[derive(Debug, PartialEq)]
enum BranchDelivery {
    /// Public requested, or no depot fell back.
    AsRequested,
    /// Some game depots came from public. Normal for betas that only change
    /// part of the game; logged so it isn't invisible.
    Partial(Vec<String>),
    /// Every game depot came from public: the branch content was never
    /// delivered (missing branch, wrong/absent password). Packing it under the
    /// requested branch name would mislabel public content.
    FellBackEntirely,
}

/// Decides how a non-public branch was delivered from the depots that were
/// downloaded and the ones DepotDownloader fell back to public for. Only the
/// game's own depots count (`is_game_depot`): shared redists always come from
/// their own app's public branch (228980 has no betas), and DLC depots rarely
/// carry the game's betas, and those listed under a DLC app are taken from
/// public without the fallback warning. Counting a DLC as "delivered" would
/// let a wrong beta password pack public content under the beta's name.
fn classify_branch_delivery(
    requested_branch: &str,
    downloaded_depots: &[String],
    fallback_depots: &std::collections::HashSet<String>,
    is_game_depot: impl Fn(&str) -> bool,
) -> BranchDelivery {
    let branch = requested_branch.trim();
    if branch.is_empty() || branch.eq_ignore_ascii_case("public") {
        return BranchDelivery::AsRequested;
    }
    let game_depots: Vec<&String> = downloaded_depots.iter().filter(|d| is_game_depot(d)).collect();
    let mut fell_back: Vec<String> = game_depots
        .iter()
        .filter(|d| fallback_depots.contains(d.as_str()))
        .map(|d| d.to_string())
        .collect();
    fell_back.sort_by_key(|d| depot_sort_key(d));

    if fell_back.is_empty() {
        BranchDelivery::AsRequested
    } else if fell_back.len() == game_depots.len() {
        BranchDelivery::FellBackEntirely
    } else {
        BranchDelivery::Partial(fell_back)
    }
}

/// Whether DepotDownloader reported `depot` as belonging to a DLC. A dlcappid
/// equal to the game's own appid marks a base-game depot, as in
/// `select_primary_depot`.
fn is_dlc_depot(
    depot_dlcappids: &std::collections::HashMap<String, String>,
    depot: &str,
    app_id: &str,
) -> bool {
    depot_dlcappids.get(depot).is_some_and(|dlc| dlc != app_id)
}

/// Lists the depot directories DepotDownloader produced under `depots/`.
fn downloaded_depot_ids(staging_dir: &std::path::Path) -> Vec<String> {
    std::fs::read_dir(staging_dir.join("depots"))
        .map(|entries| {
            entries
                .flatten()
                .filter(|e| e.path().is_dir())
                .map(|e| e.file_name().to_string_lossy().to_string())
                .filter(|name| name.chars().all(|c| c.is_ascii_digit()))
                .collect()
        })
        .unwrap_or_default()
}

/// Max overwritten paths listed per depot in the log; the rest are counted.
const COLLISION_SAMPLE_FILES: usize = 10;

/// Log lines describing files one game depot replaced with a different version
/// while merging into the install folder. Empty when there were no collisions.
fn describe_depot_collisions(
    collisions: &[crate::job_finalization::DepotCollision],
) -> Vec<String> {
    let mut lines = Vec::new();
    for collision in collisions {
        lines.push(format!(
            "WARNING: depot {} replaced {} file(s) from another depot with different versions. \
             Some games are made this way, but it can also mean the download mixes two variants \
             of the game (e.g. a regional depot); check the depot list.",
            collision.depot_id,
            collision.files.len()
        ));
        for file in collision.files.iter().take(COLLISION_SAMPLE_FILES) {
            lines.push(format!("  replaced: {file}"));
        }
        let rest = collision.files.len().saturating_sub(COLLISION_SAMPLE_FILES);
        if rest > 0 {
            lines.push(format!("  ...and {rest} more"));
        }
    }
    lines
}

/// Payload for `dd:compression_summary`: raw numbers for the finished-job card
/// (the frontend formats them in the user's language).
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct CompressionSummaryPayload {
    job_id: String,
    level: CompressionLevel,
    elapsed_secs: u64,
    source_bytes: u64,
    archive_bytes: u64,
}

/// Payload for `dd:hash_progress` (percent of the archive hashed so far) and
/// `dd:verify_progress` (percent of the downloaded files checked so far).
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct HashProgressPayload {
    job_id: String,
    percent: u8,
}

/// Payload for `dd:build_mismatch`: the build Steam actually served is older
/// than the branch's current build per a second, independent source.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct BuildMismatchPayload {
    job_id: String,
    downloaded_build: String,
    latest_build: String,
}

/// True when `latest` is a strictly newer numeric build ID than `downloaded`.
/// Non-numeric or equal IDs never warn; an *older* `latest` means the mirror is
/// lagging, not that Steam served a stale build, so that doesn't warn either.
fn is_stale_build(downloaded: &str, latest: &str) -> bool {
    match (downloaded.trim().parse::<u64>(), latest.trim().parse::<u64>()) {
        (Ok(d), Ok(l)) => l > d,
        _ => false,
    }
}

/// Compares the build DepotDownloader actually downloaded against the branch's
/// current build from api.steamcmd.net (fetched fresh, not from the session
/// cache). Steam sometimes keeps serving the previous manifest for a while after
/// a branch updates, or a build shows on SteamDB before it is set live; both
/// look like "it downloaded the old build" with nothing in the UI saying so.
///
/// Best-effort and non-fatal: logs both build IDs and emits `dd:build_mismatch`
/// so the queue row shows a warning. The job continues either way.
fn check_downloaded_build_is_current(
    app_handle: &AppHandle,
    job: &JobMetadata,
    job_id: &str,
    downloaded_build: &str,
) {
    let branch = if job.branch.trim().is_empty() { "public" } else { job.branch.trim() };
    let Some(latest_build) = crate::steamcmd_api::fetch_branch_buildid_fresh(&job.app_id, branch)
    else {
        emit_log(
            app_handle,
            "system",
            &format!(
                "Build check: downloaded build {downloaded_build}; current {branch} build unavailable for comparison."
            ),
            job_id,
        );
        return;
    };

    if is_stale_build(downloaded_build, &latest_build) {
        emit_log(
            app_handle,
            "system",
            &format!(
                "WARNING: Steam served build {downloaded_build}, but the current {branch} build appears to be {latest_build}. \
                 The new build may not be live yet or Steam's servers are still updating; try again later."
            ),
            job_id,
        );
        let _ = app_handle.emit(
            "dd:build_mismatch",
            BuildMismatchPayload {
                job_id: job_id.to_string(),
                downloaded_build: downloaded_build.to_string(),
                latest_build,
            },
        );
    } else {
        emit_log(
            app_handle,
            "system",
            &format!(
                "Build check: downloaded build {downloaded_build} (current {branch} build: {latest_build})."
            ),
            job_id,
        );
    }
}

/// Maps OS selection to platform string for output naming (duplicated from metadata_resolver)
fn map_platform_for_output(os: &str) -> String {
    match os {
        "Windows x64" => "Win64".to_string(),
        "Windows x86" => "Win32".to_string(),
        "Linux x64" => "Linux64".to_string(),
        "Linux x86" => "Linux32".to_string(),
        "Linux" => "Linux64".to_string(),
        "macOS x64" => "MacOS64".to_string(),
        "macOS" => "MacOS64".to_string(),
        _ => "Win64".to_string(),
    }
}

/// Capitalizes the first letter of a string
fn capitalize_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => first.to_uppercase().chain(chars).collect(),
    }
}

/// Redacts the value following `-password` / `-branchpassword` in a
/// DepotDownloader arg vector before it is written to a log.
fn redact_dd_password_args(args: &[String]) -> Vec<String> {
    let mut redacted = Vec::with_capacity(args.len());
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        redacted.push(arg.clone());
        if (arg == "-password" || arg == "-branchpassword") && iter.next().is_some() {
            redacted.push("********".to_string());
        }
    }
    redacted
}

fn redact_7z_password_args(args: &[String]) -> Vec<String> {
    args.iter()
        .map(|arg| {
            if arg.starts_with("-p") {
                "-p********".to_string()
            } else {
                arg.clone()
            }
        })
        .collect()
}

/// Failure modes for `compress_output`. `Cancelled` means the user aborted the
/// job mid-compression and must NOT be treated as a recoverable error (which
/// would leave the uncompressed output and report the job as completed).
enum CompressionError {
    Cancelled,
    Failed(String),
}

/// Path of the first volume 7-Zip writes when splitting (`archive.7z.001`).
pub(crate) fn first_volume_path(archive_path: &std::path::Path) -> std::path::PathBuf {
    let mut name = archive_path.as_os_str().to_os_string();
    name.push(".001");
    std::path::PathBuf::from(name)
}

/// Split volumes of an archive (`archive.7z.001`, `.002`, …) in volume order.
/// 7-Zip pads numbers to three digits, so they are sorted by value: as text,
/// `.1000` would land before `.999`. Only the exact `<file_name>.NNN` shape
/// matches, never unrelated files that merely start with the same prefix.
fn split_volumes(archive_path: &std::path::Path) -> Vec<PathBuf> {
    let (Some(parent), Some(file_name)) =
        (archive_path.parent(), archive_path.file_name().and_then(|n| n.to_str()))
    else {
        return Vec::new();
    };
    let Ok(entries) = std::fs::read_dir(parent) else {
        return Vec::new();
    };
    let volume_prefix = format!("{}.", file_name);
    let mut volumes: Vec<(u64, PathBuf)> = entries
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name();
            let suffix = name.to_str()?.strip_prefix(&volume_prefix)?;
            if !suffix.chars().all(|c| c.is_ascii_digit()) {
                return None;
            }
            Some((suffix.parse().ok()?, entry.path()))
        })
        .collect();
    volumes.sort();
    volumes.into_iter().map(|(_, path)| path).collect()
}

/// Renames `archive.7z.001` to `archive.7z` when it is the only volume, i.e.
/// the archive turned out smaller than the split size. A lone volume is already
/// a complete archive. Returns whether it was renamed; an existing
/// `archive.7z` is never overwritten.
fn rename_lone_volume(archive_path: &std::path::Path) -> std::io::Result<bool> {
    let first_volume = first_volume_path(archive_path);
    if split_volumes(archive_path) != [first_volume.clone()] || archive_path.exists() {
        return Ok(false);
    }
    std::fs::rename(first_volume, archive_path)?;
    Ok(true)
}

/// Removes any archive output left behind: the single file, every split
/// volume, and the checksum file, which would otherwise describe an archive
/// that no longer exists.
pub(crate) fn remove_archive_outputs(archive_path: &std::path::Path) {
    let _ = std::fs::remove_file(archive_path);
    let _ = std::fs::remove_file(checksum_file_path(archive_path));
    for volume in split_volumes(archive_path) {
        let _ = std::fs::remove_file(volume);
    }
}

/// Per-job archive choices, resolved from the job's settings.
struct ArchiveOptions<'a> {
    password: Option<&'a str>,
    custom_args: Option<&'a str>,
    split_volume_size: Option<&'a str>,
    level: CompressionLevel,
    test_archive: bool,
}

/// What a finished compression produced, for the summary line.
struct CompressionResult {
    archive_path: std::path::PathBuf,
    source_bytes: u64,
    archive_bytes: u64,
    elapsed: Duration,
}

/// Compresses the finalized output folder using 7-Zip.
/// On success, deletes the uncompressed folder and returns the archive path.
/// On failure, leaves the folder intact and returns an error.
fn compress_output(
    app_handle: &AppHandle,
    output_path: &std::path::Path,
    job_id: &str,
    options: &ArchiveOptions,
) -> Result<CompressionResult, CompressionError> {
    let ArchiveOptions {
        password: compression_password,
        custom_args: custom_compression_args,
        split_volume_size,
        level,
        test_archive,
    } = *options;
    let archive_path = resolve_archive_path(output_path);

    // When splitting, 7-Zip writes archive.7z.001, .002, … rather than
    // archive.7z itself, so check for the first volume in that case.
    let split = split_volume_size.is_some();
    let first_volume_path = first_volume_path(&archive_path);
    let existing = if split {
        &first_volume_path
    } else {
        &archive_path
    };
    if existing.exists() {
        return Err(CompressionError::Failed(format!(
            "Archive already exists: {}",
            existing.display()
        )));
    }
    // A leftover checksum file (its archive was moved or deleted by hand)
    // would make the new archive look corrupt.
    let _ = std::fs::remove_file(checksum_file_path(&archive_path));

    let args = calculate_7z_compression_args(
        output_path,
        &archive_path,
        compression_password,
        custom_compression_args,
        split_volume_size,
        level,
    );
    let redacted_args = redact_7z_password_args(&args);
    #[cfg(windows)]
    let mut retyped_links = crate::zip_runner::RetypedLinks::default();
    #[cfg(windows)]
    if args.iter().any(|arg| arg.eq_ignore_ascii_case("-snl")) {
        retyped_links.retype(output_path).map_err(|err| {
            CompressionError::Failed(format!("Could not prepare folder links for 7-Zip: {err}"))
        })?;
    }
    // Measured now: the source folder is deleted once the archive is done.
    let source_bytes = crate::acf_generator::calculate_size_on_disk(output_path);
    let started = std::time::Instant::now();

    emit_log(
        app_handle,
        "system",
        &format!("7-Zip command: 7zz {}", redacted_args.join(" ")),
        job_id,
    );

    // The cancel flag was reset when this job started (run_depotdownloader),
    // so any cancel the user made since then, including one landing between
    // the "compressing" status and this point, is honored here.
    let zip_state = app_handle.state::<SevenZipRunnerState>();
    let exit_code = match run_7zip_blocking(app_handle, &zip_state, args) {
        Ok(SevenZipOutcome::Exited(code)) => code,
        Ok(SevenZipOutcome::Cancelled) => {
            // User cancelled: remove any partial archive output (a single file,
            // or all .001/.002/… volumes when splitting) and signal cancel so
            // the worker stops the queue instead of falling through to success.
            remove_archive_outputs(&archive_path);
            return Err(CompressionError::Cancelled);
        }
        Err(err) => {
            remove_archive_outputs(&archive_path);
            return Err(CompressionError::Failed(err));
        }
    };

    if exit_code != 0 {
        // Clean up partial archive output if any exists
        remove_archive_outputs(&archive_path);
        return Err(CompressionError::Failed(format!(
            "7-Zip exited with code {}",
            exit_code
        )));
    }

    // When splitting, the single archive.7z never exists; the first volume
    // (archive.7z.001) is the canonical "did it produce output" marker.
    let produced = if split {
        first_volume_path.exists()
    } else {
        archive_path.exists()
    };
    if !produced {
        return Err(CompressionError::Failed(
            "Archive not found after compression".to_string(),
        ));
    }

    let elapsed = started.elapsed();

    let mut renamed = false;
    if split {
        match rename_lone_volume(&archive_path) {
            Ok(done) => renamed = done,
            // The .001 file is still a good archive under its original name.
            Err(err) => emit_log(
                app_handle,
                "system",
                &format!("Could not rename the only archive part to .7z: {err}"),
                job_id,
            ),
        }
        if renamed {
            emit_log(
                app_handle,
                "system",
                "The archive fits in one part, so it was renamed to .7z.",
                job_id,
            );
        }
    }
    let archive_bytes = archive_output_bytes(&archive_path);

    // Optional integrity check, BEFORE the uncompressed folder is deleted, so
    // a bad archive never costs the user their only good copy.
    if test_archive {
        let target = if split && !renamed { &first_volume_path } else { &archive_path };
        emit_status(app_handle, "testing", None, job_id);
        emit_log(app_handle, "system", "Testing archive integrity...", job_id);
        match run_7zip_blocking(
            app_handle,
            &zip_state,
            crate::zip_runner::archive_test_args(target, compression_password),
        ) {
            Ok(SevenZipOutcome::Exited(0)) => {
                emit_log(app_handle, "system", "Archive test passed.", job_id);
            }
            Ok(SevenZipOutcome::Exited(code)) => {
                remove_archive_outputs(&archive_path);
                return Err(CompressionError::Failed(format!(
                    "Archive test failed (7-Zip exit code {code}); the archive was removed and the uncompressed folder kept"
                )));
            }
            Ok(SevenZipOutcome::Cancelled) => {
                remove_archive_outputs(&archive_path);
                return Err(CompressionError::Cancelled);
            }
            Err(err) => {
                remove_archive_outputs(&archive_path);
                return Err(CompressionError::Failed(format!("Archive test could not run: {err}")));
            }
        }
    }

    // Default behavior: Remove uncompressed folder after successful compression
    // Future: Make this configurable via settings (keep_uncompressed)
    emit_log(
        app_handle,
        "system",
        "Removing uncompressed folder...",
        job_id,
    );

    if let Err(e) = std::fs::remove_dir_all(output_path) {
        emit_log(
            app_handle,
            "system",
            &format!(
                "Warning: Failed to remove folder: {}. Archive still created successfully.",
                e
            ),
            job_id,
        );
        // Don't fail job - archive was created successfully
    } else {
        emit_log(
            app_handle,
            "system",
            "Uncompressed folder removed.",
            job_id,
        );
    }

    Ok(CompressionResult { archive_path, source_bytes, archive_bytes, elapsed })
}

/// Hashes the finished archive (every volume when split) and saves the result
/// as `<archive>.sha256`. Failing to save that file is only logged: the hashes
/// are still good for templates.
fn create_checksums(
    app_handle: &AppHandle,
    archive_path: &std::path::Path,
    job_id: &str,
) -> Result<Vec<TemplateChecksum>, HashError> {
    emit_status(app_handle, "hashing", None, job_id);
    emit_log(app_handle, "system", "Creating SHA-256 checksums...", job_id);

    let mut files = split_volumes(archive_path);
    if archive_path.is_file() {
        files.insert(0, archive_path.to_path_buf());
    }

    let zip_state = app_handle.state::<SevenZipRunnerState>();
    let checksums = hash_files(
        &files,
        || zip_state.is_cancelled(),
        |percent| {
            let _ = app_handle.emit(
                "dd:hash_progress",
                HashProgressPayload { job_id: job_id.to_string(), percent },
            );
        },
    )?;

    let message = match write_checksum_file(archive_path, &checksums) {
        Ok(path) => format!("Checksum file created: {}", path.display()),
        Err(err) => format!("Failed to write checksum file: {err}"),
    };
    emit_log(app_handle, "system", &message, job_id);

    Ok(checksums)
}

/// Total size of an archive's output: the single file, or every split volume.
fn archive_output_bytes(archive_path: &std::path::Path) -> u64 {
    let single = std::fs::metadata(archive_path).map(|m| m.len()).unwrap_or(0);
    let volumes: u64 = split_volumes(archive_path)
        .iter()
        .filter_map(|path| std::fs::metadata(path).ok())
        .map(|m| m.len())
        .sum();
    single + volumes
}

/// Human-readable byte size, binary units ("143.2 GiB"), matching how 7-Zip
/// and most file managers report large sizes.
fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 { format!("{bytes} B") } else { format!("{value:.1} {}", UNITS[unit]) }
}

fn format_elapsed(elapsed: Duration) -> String {
    let secs = elapsed.as_secs();
    match (secs / 3600, (secs % 3600) / 60, secs % 60) {
        (0, 0, s) => format!("{s}s"),
        (0, m, s) => format!("{m}m {s:02}s"),
        (h, m, s) => format!("{h}h {m:02}m {s:02}s"),
    }
}

/// One-line compression summary: level, time, size before/after, ratio.
fn compression_summary(level: CompressionLevel, result: &CompressionResult) -> String {
    let mut line = format!(
        "Compression summary: {} level, {}, {} -> {}",
        level.label(),
        format_elapsed(result.elapsed),
        format_bytes(result.source_bytes),
        format_bytes(result.archive_bytes),
    );
    if result.source_bytes > 0 && result.archive_bytes > 0 {
        let ratio = result.archive_bytes as f64 / result.source_bytes as f64 * 100.0;
        line.push_str(&format!(" ({ratio:.1}% of original, {:.1}% saved)", 100.0 - ratio));
    }
    line
}

/// Builds DepotDownloader command-line arguments from job metadata.
///
/// `config_dir`, when provided, is passed as `-config-dir` so the fork stores its
/// account file (the saved login/refresh token) there instead of in the OS
/// isolated-storage location — keeping it in OmniPacker's portable-aware data
/// folder alongside `login.dat`.
fn build_depot_args(job: &JobMetadata, config_dir: Option<&str>) -> Result<Vec<String>, String> {
    // Byte counts for the progress bars. See parse_progress_line.
    let mut args = vec!["-progress".to_string()];

    if job.verify_download {
        args.push("-verify-download".to_string());
    }

    if let Some(dir) = config_dir {
        if !dir.is_empty() {
            args.push("-config-dir".to_string());
            args.push(dir.to_string());
        }
    }

    if !job.app_id.is_empty() && job.app_id != "unknown" {
        args.push("-app".to_string());
        args.push(job.app_id.clone());
    }

    if !job.branch.is_empty() {
        args.push("-branch".to_string());
        args.push(job.branch.clone());

        // -branchpassword unlocks a password-protected beta. DepotDownloader
        // rejects it without a -branch, and "public" is never password-gated, so
        // only emit it for a non-public branch with a password supplied.
        if !job.branch_password.is_empty() && job.branch != "public" {
            args.push("-branchpassword".to_string());
            args.push(job.branch_password.clone());
        }
    }

    let (os, arch) = map_os_selection(&job.os);
    args.push("-os".to_string());
    args.push(os.to_string());
    args.push("-osarch".to_string());
    args.push(arch.to_string());

    if let Some(lang) = language_arg(job) {
        args.push("-language".to_string());
        args.push(lang);
    }

    args.extend(depot_selection_args(job)?);

    if job.qr_enabled {
        args.push("-qr".to_string());
        // -remember-password makes DepotDownloader open a PERSISTENT QR session
        // (IsPersistentSession=true) and store the resulting refresh token, so
        // subsequent queued jobs can reuse the login without re-scanning the QR.
        // Without it the QR token is non-persistent and Steam rejects its reuse
        // on job 2+ with AccessDenied.
        args.push("-remember-password".to_string());

        // Wipe the stored token after the final queue job when the user did not
        // opt into saving credentials (see the username branch below).
        if job.clear_token {
            args.push("-clear-token".to_string());
        }
    } else if !job.username.is_empty() {
        args.push("-username".to_string());
        args.push(job.username.clone());

        if !job.password.is_empty() {
            args.push("-password".to_string());
            args.push(job.password.clone());
        }
        args.push("-remember-password".to_string());

        // Set by the frontend on the final queue job when the user did not opt
        // into saving credentials. DepotDownloader still reuses the stored token
        // for every job in the queue (no Steam Guard re-prompt), then wipes it
        // from disk after this last job so nothing persists past the queue.
        if job.clear_token {
            args.push("-clear-token".to_string());
        }
    }
    // If both username and password are empty, attempt anonymous download (no auth args)

    Ok(args)
}


#[tauri::command]
pub fn run_depotdownloader(
    app_handle: AppHandle,
    state: State<'_, DepotRunnerState>,
    job: JobMetadata,
) -> Result<String, String> {
    let job_id = {
        let mut guard = state
            .inner
            .lock()
            .map_err(|_| "Failed to lock DepotDownloader state".to_string())?;

        if guard.child.is_some() {
            return Err("DepotDownloader is already running".to_string());
        }
        // Forget a 7-Zip cancel left over from a previous job. Done here, at
        // job start, rather than right before compressing: the frontend routes
        // Cancel to 7-Zip as soon as the "compressing" status arrives, and a
        // reset after that point would silently swallow the user's cancel.
        app_handle.state::<SevenZipRunnerState>().reset_cancel();

        let job_id = generate_job_id();
        guard.begin_job(job_id.clone());
        job_id
    };

    emit_status(&app_handle, "starting", None, &job_id);

    let app_handle_clone = app_handle.clone();
    let state_handle = state.inner.clone();
    let job_clone = job.clone();
    let job_id_clone = job_id.clone();

    thread::spawn(move || {
        run_depotdownloader_worker(app_handle_clone, state_handle, job_clone, job_id_clone);
    });

    Ok(job_id)
}

fn run_depotdownloader_worker(
    app_handle: AppHandle,
    state_handle: Arc<Mutex<RunningJobState>>,
    job: JobMetadata,
    job_id: String,
) {
    let path = match resolve_depotdownloader_path(&app_handle) {
        Ok(path) => path,
        Err(err) => {
            emit_log(
                &app_handle,
                "system",
                &format!("Failed to resolve DepotDownloader path: {err}"),
                &job_id,
            );
            emit_status(&app_handle, "error", None, &job_id);
            clear_runner_state(&state_handle, &job_id);
            return;
        }
    };

    let dirs = match create_job_dirs(&app_handle, &job_id) {
        Ok(dirs) => dirs,
        Err(err) => {
            emit_log(
                &app_handle,
                "system",
                &format!("Failed to prepare the job's folders: {err}"),
                &job_id,
            );
            emit_status(&app_handle, "error", None, &job_id);
            clear_runner_state(&state_handle, &job_id);
            return;
        }
    };
    let staging_dir = dirs.staging.clone();

    emit_log(
        &app_handle,
        "system",
        &format!("Job ID: {}", job_id),
        &job_id,
    );
    emit_log(
        &app_handle,
        "system",
        &format!("Staging directory: {}", staging_dir.display()),
        &job_id,
    );

    if let Err(err) =
        run_preflight_before_download(&app_handle, &state_handle, &job, &job_id, &staging_dir)
    {
        emit_log(
            &app_handle,
            "system",
            &format!("Preflight failed: {err}"),
            &job_id,
        );
        emit_status(&app_handle, "error", None, &job_id);
        let _ = cleanup_staging_dir(&staging_dir);
        clear_runner_state(&state_handle, &job_id);
        return;
    }

    // Cancelled during preflight. A retry may already have started the next job,
    // so the ID has to be ours, not just set.
    if let Ok(guard) = state_handle.lock() {
        if guard.job_id.as_deref() != Some(job_id.as_str()) {
            let _ = cleanup_staging_dir(&staging_dir);
            return;
        }
    }

    emit_log(
        &app_handle,
        "system",
        "Starting DepotDownloader...",
        &job_id,
    );

    // Keep the saved login token in OmniPacker's portable-aware config dir (next
    // to login.dat) rather than the fork's default isolated-storage location. A
    // failure here is non-fatal: omit -config-dir and let the fork fall back.
    let config_dir = crate::output_dir::resolve_config_dir(&app_handle)
        .ok()
        .map(|dir| dir.to_string_lossy().into_owned());

    let args = match build_depot_args(&job, config_dir.as_deref()) {
        Ok(args) => args,
        Err(err) => {
            emit_log(
                &app_handle,
                "system",
                &format!("Failed to build DepotDownloader args: {err}"),
                &job_id,
            );
            emit_status(&app_handle, "error", None, &job_id);
            let _ = cleanup_staging_dir(&staging_dir);
            clear_runner_state(&state_handle, &job_id);
            return;
        }
    };

    // Open a main diagnostic log file for this DD run (no-op unless --debug)
    let mut main_log = DebugLog::new(&app_handle, "dd-main");

    let redacted_args = redact_dd_password_args(&args);

    debug_log!(main_log, "=== DD Main Log ===");
    debug_log!(main_log, "Binary: {}", path.display());
    debug_log!(main_log, "Args: {}", redacted_args.join(" "));
    debug_log!(main_log, "Working dir: {}", staging_dir.display());

    emit_log(
        &app_handle,
        "system",
        &format!("DepotDownloader args: {}", redacted_args.join(" ")),
        &job_id,
    );

    let mut command = Command::new(&path);
    command.args(&args);
    command.current_dir(&staging_dir);
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());
    command.stdin(Stdio::piped());

    // Hide console window on Windows (skip when --debug is passed to allow
    // diagnosing issues that only reproduce under CREATE_NO_WINDOW).
    #[cfg(windows)]
    {
        let debug_mode = crate::debug_console::debug_console_enabled_static(&app_handle);
        if debug_mode {
            debug_log!(main_log, "DEBUG MODE: skipping CREATE_NO_WINDOW");
        } else {
            debug_log!(main_log, "Using CREATE_NO_WINDOW");
            command.creation_flags(0x08000000); // CREATE_NO_WINDOW
        }
    }

    debug_log!(main_log, "Spawning...");

    let mut child = match command.spawn() {
        Ok(child) => {
            debug_log!(main_log, "Spawn OK, pid: {}", child.id());
            child
        }
        Err(err) => {
            debug_log!(main_log, "Spawn FAILED: {err}");
            emit_status(&app_handle, "error", None, &job_id);
            let _ = cleanup_staging_dir(&staging_dir);
            clear_runner_state(&state_handle, &job_id);
            emit_log(
                &app_handle,
                "system",
                &format!("Failed to spawn DepotDownloader: {err}"),
                &job_id,
            );
            return;
        }
    };

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let stdin = child.stdin.take();

    if let Ok(mut guard) = state_handle.lock() {
        if let Err(mut child) = guard.attach_child(&job_id, child) {
            // Cancelled while it was starting.
            let _ = child.kill();
            let _ = child.wait();
            let _ = cleanup_staging_dir(&staging_dir);
            return;
        }
        guard.stdin = stdin;
        guard.download_started = true;
        guard.staging_dir = Some(staging_dir.clone());
    }

    emit_status(&app_handle, "running", None, &job_id);

    let stdout_handle = stdout.map(|stream| {
        spawn_log_reader(
            app_handle.clone(),
            stream,
            "stdout",
            job_id.clone(),
        )
    });
    let stderr_handle = stderr.map(|stream| {
        spawn_log_reader(
            app_handle.clone(),
            stream,
            "stderr",
            job_id.clone(),
        )
    });

    if let (Some(stdout_h), Some(stderr_h)) = (stdout_handle, stderr_handle) {
        if let Ok(mut guard) = state_handle.lock() {
            guard.log_reader_threads = Some((stdout_h, stderr_h));
        }
    }

    let app_handle_clone = app_handle.clone();
    let job_id_for_monitor = job_id.clone();
    let job_for_monitor = job.clone();
    let dirs_for_monitor = dirs;
    let staging_dir_for_monitor = staging_dir.clone();

    thread::spawn(move || {
    // Move main_log into monitor thread for exit code logging
    let mut main_log = main_log;
    loop {
        let status = {
            let mut lock = match state_handle.lock() {
                Ok(lock) => lock,
                Err(_) => {
                    emit_status(&app_handle_clone, "error", None, &job_id_for_monitor);
                    // Clean up staging on error
                    let _ = cleanup_staging_dir(&staging_dir_for_monitor);
                    return;
                }
            };

            // Cancelled, and possibly replaced by the next job already.
            if lock.job_id.as_deref() != Some(job_id_for_monitor.as_str()) {
                return;
            }

            let Some(child) = lock.child.as_mut() else {
                return;
            };

            match child.try_wait() {
                Ok(Some(status)) => {
                    lock.child = None;
                    Some(status)
                }
                Ok(None) => None,
                Err(err) => {
                    lock.child = None;
                    emit_status(&app_handle_clone, "error", None, &job_id_for_monitor);
                    eprintln!("Failed to wait on DepotDownloader: {err}");
                    // Clean up staging on error
                    let _ = cleanup_staging_dir(&staging_dir_for_monitor);
                    clear_runner_state(&state_handle, &job_id_for_monitor);
                    return;
                }
            }
        };

        if let Some(status) = status {
            let exit_code = status.code();
            debug_log!(main_log, "DD exited with code: {:?}", exit_code);
            #[cfg(windows)]
            {
                // On Windows, also log the raw exit status for NTSTATUS codes
                debug_log!(
                    main_log,
                    "DD raw exit status: 0x{:08X}",
                    status.code().unwrap_or(0) as u32
                );
            }

            // CRITICAL: Wait for the log reader threads first. The metadata needs
            // every timestamp, and on failure the last lines say what went wrong.
            if let Ok(mut guard) = state_handle.lock() {
                if let Some((stdout_h, stderr_h)) = guard.log_reader_threads.take() {
                    drop(guard); // Release lock before joining
                    let _ = stdout_h.join();
                    let _ = stderr_h.join();
                }
            }

            emit_log(
                &app_handle_clone,
                "system",
                &format!("DepotDownloader exited with code: {:?}", exit_code),
                &job_id_for_monitor,
            );

            if exit_code == Some(0) {
                // Branch fallback check: DepotDownloader silently swaps in public
                // for depots with no manifest on the requested branch, and the
                // output would still be named after the requested branch.
                let (fallback_depots, unavailable_depots, depot_dlcappids, failed_links) = state_handle
                    .lock()
                    .map(|g| {
                        (
                            g.branch_fallback_depots.clone(),
                            g.unavailable_depots.clone(),
                            g.depot_dlcappids.clone(),
                            g.failed_links,
                        )
                    })
                    .unwrap_or_default();
                let downloaded = downloaded_depot_ids(&staging_dir_for_monitor);
                let delivery = classify_branch_delivery(
                    &job_for_monitor.branch,
                    &downloaded,
                    &fallback_depots,
                    |d| {
                        !crate::shared_depots::is_shared_depot(d)
                            && !is_dlc_depot(&depot_dlcappids, d, &job_for_monitor.app_id)
                    },
                );
                report_dlc_status(
                    &app_handle_clone,
                    &job_for_monitor,
                    &job_id_for_monitor,
                    &downloaded,
                    &unavailable_depots,
                );
                match delivery {
                    BranchDelivery::AsRequested => {}
                    BranchDelivery::Partial(depots) => {
                        emit_log(
                            &app_handle_clone,
                            "system",
                            &format!(
                                "Note: branch '{}' has no build for depot(s) {}; those came from public. \
                                 This is normal when a beta only changes part of the game.",
                                job_for_monitor.branch,
                                depots.join(", ")
                            ),
                            &job_id_for_monitor,
                        );
                    }
                    BranchDelivery::FellBackEntirely => {
                        emit_log(
                            &app_handle_clone,
                            "system",
                            &format!(
                                "Branch '{}' was not found or is not accessible (it may not exist, or it needs a \
                                 password). DepotDownloader downloaded the public branch instead, so the job was \
                                 stopped rather than pack public files under the '{}' name. Check the branch name \
                                 and password, or queue it as public.",
                                job_for_monitor.branch, job_for_monitor.branch
                            ),
                            &job_id_for_monitor,
                        );
                        emit_status(&app_handle_clone, "error", None, &job_id_for_monitor);
                        let _ = cleanup_staging_dir(&staging_dir_for_monitor);
                        clear_runner_state(&state_handle, &job_id_for_monitor);
                        return;
                    }
                }

                emit_log(
                    &app_handle_clone,
                    "system",
                    "Deriving metadata from download output...",
                    &job_id_for_monitor,
                );

                if let Err(err) = derive_metadata_from_download(
                    &app_handle_clone,
                    &job_for_monitor,
                    &job_id_for_monitor,
                    &staging_dir_for_monitor,
                ) {
                    emit_log(
                        &app_handle_clone,
                        "system",
                        &format!("Failed to derive metadata: {}", err),
                        &job_id_for_monitor,
                    );
                    emit_status(&app_handle_clone, "error", None, &job_id_for_monitor);
                    let _ = cleanup_staging_dir(&staging_dir_for_monitor);
                    clear_runner_state(&state_handle, &job_id_for_monitor);
                    return;
                }

                emit_log(
                    &app_handle_clone,
                    "system",
                    "Download completed successfully. Finalizing output...",
                    &job_id_for_monitor,
                );
                emit_status(&app_handle_clone, "finalizing", None, &job_id_for_monitor);

                let compression_enabled = !job_for_monitor.skip_compression;
                let launch_options = job_for_monitor.add_appid_file.then(|| {
                    let (os, arch) = map_os_selection(&job_for_monitor.os);
                    crate::steamcmd_api::fetch_launch_options(
                        &job_for_monitor.app_id,
                        os,
                        arch,
                        &job_for_monitor.branch,
                    )
                });
                match finalize_job(
                    &app_handle_clone,
                    &job_id_for_monitor,
                    &dirs_for_monitor,
                    compression_enabled,
                    launch_options.as_deref(),
                ) {
                    Ok(finalized) => {
                        let output_path = finalized.path;
                        emit_log(
                            &app_handle_clone,
                            "system",
                            &format!("Finalization complete. Output: {}", output_path.display()),
                            &job_id_for_monitor,
                        );
                        if failed_links > 0 {
                            emit_log(
                                &app_handle_clone,
                                "system",
                                &failed_links_warning(failed_links, cfg!(windows)),
                                &job_id_for_monitor,
                            );
                            let _ = app_handle_clone.emit(
                                "dd:failed_links",
                                FailedLinksPayload {
                                    job_id: job_id_for_monitor.clone(),
                                    count: failed_links,
                                },
                            );
                        }
                        for line in describe_depot_collisions(&finalized.collisions) {
                            emit_log(&app_handle_clone, "system", &line, &job_id_for_monitor);
                        }
                        if let Some(note) = &finalized.appid_file_note {
                            emit_log(&app_handle_clone, "system", note, &job_id_for_monitor);
                        }
                        if let Ok(metadata) =
                            JobMetadataFile::read_from_dir(&staging_dir_for_monitor)
                        {
                            let mut template_metadata = TemplateMetadata::from_job_metadata(&metadata);
                            template_metadata.set_uploader(
                                job_for_monitor.uploader_name.clone(),
                            );
                            template_metadata.set_upload_date(
                                job_for_monitor.upload_date.clone(),
                            );
                            // Pack time, for custom profiles that use {{upload_datetime_utc}}.
                            template_metadata.set_packaged_at(chrono::Utc::now());
                            app_handle_clone
                                .state::<TemplateMetadataState>()
                                .set(template_metadata);
                        }

                        // === COMPRESSION PHASE ===
                        let mut final_output_path = output_path.clone();
                        let mut archive_created = false;
                        let mut compression_cancelled = false;
                        if job_for_monitor.skip_compression {
                            emit_log(
                                &app_handle_clone,
                                "system",
                                "Compression skipped (disabled in settings).",
                                &job_id_for_monitor,
                            );
                        } else {
                            emit_status(&app_handle_clone, "compressing", None, &job_id_for_monitor);
                            emit_log(
                                &app_handle_clone,
                                "system",
                                "Starting compression with 7-Zip...",
                                &job_id_for_monitor,
                            );

                            let compression_password =
                                if job_for_monitor.compression_password_enabled {
                                    let password =
                                        job_for_monitor.compression_password.as_str();
                                    if password.trim().is_empty() {
                                        None
                                    } else {
                                        Some(password)
                                    }
                                } else {
                                    None
                                };

                            let custom_args_raw = job_for_monitor.custom_compression_args.as_str();
                            let custom_compression_args = if custom_args_raw.trim().is_empty() {
                                None
                            } else {
                                let (_accepted, rejected) = filter_custom_args(custom_args_raw);
                                if !rejected.is_empty() {
                                    emit_log(
                                        &app_handle_clone,
                                        "system",
                                        &format!(
                                            "Ignored custom 7-Zip arguments that aren't allowed: {}",
                                            rejected.join(", ")
                                        ),
                                        &job_id_for_monitor,
                                    );
                                }
                                Some(custom_args_raw)
                            };

                            let split_size_raw = job_for_monitor.split_volume_size.trim();
                            let split_volume_size = if split_size_raw.is_empty() {
                                None
                            } else {
                                Some(split_size_raw)
                            };

                            match compress_output(
                                &app_handle_clone,
                                &output_path,
                                &job_id_for_monitor,
                                &ArchiveOptions {
                                    password: compression_password,
                                    custom_args: custom_compression_args,
                                    split_volume_size,
                                    level: job_for_monitor.compression_level,
                                    test_archive: job_for_monitor.test_archive,
                                },
                            ) {
                                Ok(result) => {
                                    emit_log(
                                        &app_handle_clone,
                                        "system",
                                        &format!("Compression complete: {}", result.archive_path.display()),
                                        &job_id_for_monitor,
                                    );
                                    emit_log(
                                        &app_handle_clone,
                                        "system",
                                        &compression_summary(job_for_monitor.compression_level, &result),
                                        &job_id_for_monitor,
                                    );
                                    let _ = app_handle_clone.emit(
                                        "dd:compression_summary",
                                        CompressionSummaryPayload {
                                            job_id: job_id_for_monitor.clone(),
                                            level: job_for_monitor.compression_level,
                                            elapsed_secs: result.elapsed.as_secs(),
                                            source_bytes: result.source_bytes,
                                            archive_bytes: result.archive_bytes,
                                        },
                                    );
                                    final_output_path = result.archive_path;
                                    archive_created = true;
                                }
                                Err(CompressionError::Failed(err)) => {
                                    // Genuine compression error: keep the
                                    // uncompressed output and let the job finish
                                    // as completed so the user still gets files.
                                    emit_log(
                                        &app_handle_clone,
                                        "system",
                                        &format!("Compression failed: {}. Uncompressed output available.", err),
                                        &job_id_for_monitor,
                                    );
                                }
                                Err(CompressionError::Cancelled) => {
                                    // User cancelled mid-compression: do NOT fall
                                    // through to template generation / completed.
                                    compression_cancelled = true;
                                    emit_log(
                                        &app_handle_clone,
                                        "system",
                                        "Compression cancelled by user.",
                                        &job_id_for_monitor,
                                    );
                                }
                            }
                        }
                        // === END COMPRESSION ===

                        // === CHECKSUMS ===
                        // Only when something will use them: hashing re-reads the
                        // whole archive, which takes minutes on large games. A
                        // problem here never fails the job, the archive is done.
                        let mut hashing_cancelled = false;
                        if archive_created
                            && (job_for_monitor.create_checksum_file
                                || profiles_use_checksums(&job_for_monitor.template_profiles))
                        {
                            match create_checksums(
                                &app_handle_clone,
                                &final_output_path,
                                &job_id_for_monitor,
                            ) {
                                Ok(checksums) => {
                                    let metadata_state =
                                        app_handle_clone.state::<TemplateMetadataState>();
                                    if let Some(mut template_metadata) = metadata_state.get() {
                                        template_metadata.set_checksums(checksums);
                                        metadata_state.set(template_metadata);
                                    }
                                }
                                Err(HashError::Failed(err)) => {
                                    emit_log(
                                        &app_handle_clone,
                                        "system",
                                        &format!("Could not create checksums: {err}. The archive was kept."),
                                        &job_id_for_monitor,
                                    );
                                }
                                Err(HashError::Cancelled) => {
                                    hashing_cancelled = true;
                                    emit_log(
                                        &app_handle_clone,
                                        "system",
                                        "Checksums cancelled by user. The finished archive was kept.",
                                        &job_id_for_monitor,
                                    );
                                }
                            }
                        }
                        // === END CHECKSUMS ===

                        // === TEMPLATE GENERATION ===
                        // Generate the template text file next to the output. This
                        // runs even when compression was cancelled: the uncompressed
                        // output folder is kept in that case (the partial archive was
                        // removed, so final_output_path points at the folder), and the
                        // template describes the output regardless of whether it was
                        // ever compressed.
                        if let Some(template_metadata) = app_handle_clone
                            .state::<TemplateMetadataState>()
                            .get()
                        {
                            emit_log(
                                &app_handle_clone,
                                "system",
                                "Generating template file...",
                                &job_id_for_monitor,
                            );

                            // Render one .txt per profile the frontend selected.
                            // An empty list falls back to the default template.
                            match write_template_files(
                                &final_output_path,
                                &template_metadata,
                                &job_for_monitor.template_profiles,
                            ) {
                                Ok(()) => {
                                    emit_log(
                                        &app_handle_clone,
                                        "system",
                                        "Template file generated successfully.",
                                        &job_id_for_monitor,
                                    );
                                }
                                Err(err) => {
                                    emit_log(
                                        &app_handle_clone,
                                        "system",
                                        &format!("Failed to generate template file: {}", err),
                                        &job_id_for_monitor,
                                    );
                                }
                            }
                        }
                        // === END TEMPLATE GENERATION ===

                        if compression_cancelled || hashing_cancelled {
                            // The user cancelled during compression or hashing. The
                            // output (the uncompressed folder, or the finished archive
                            // when hashing) and its template are kept; mark the job
                            // cancelled (not completed, so the frontend halts the queue
                            // instead of advancing) and clean up staging.
                            emit_status(&app_handle_clone, "cancelled", None, &job_id_for_monitor);
                        } else {
                            emit_status(&app_handle_clone, "completed", Some(0), &job_id_for_monitor);
                        }
                        // Cleanup staging after finalization (kept output folder is
                        // separate from staging).
                        let _ = cleanup_staging_dir(&staging_dir_for_monitor);
                    }
                    Err(err) => {
                        emit_log(
                            &app_handle_clone,
                            "system",
                            &format!("Finalization failed: {}", err),
                            &job_id_for_monitor,
                        );
                        emit_status(&app_handle_clone, "finalization_failed", None, &job_id_for_monitor);
                        // Cleanup staging on finalization failure
                        let _ = cleanup_staging_dir(&staging_dir_for_monitor);
                    }
                }
            } else {
                // Failure: cleanup staging
                emit_status(&app_handle_clone, "exited", exit_code, &job_id_for_monitor);
                emit_log(
                    &app_handle_clone,
                    "system",
                    "Job failed. Cleaning up staging directory.",
                    &job_id_for_monitor,
                );
                let _ = cleanup_staging_dir(&staging_dir_for_monitor);
            }

            clear_runner_state(&state_handle, &job_id_for_monitor);
            return;
        }

        thread::sleep(Duration::from_millis(100));
    } // end loop
    }); // end thread::spawn
}

#[tauri::command]
pub fn cancel_depotdownloader(
    app_handle: AppHandle,
    state: State<'_, DepotRunnerState>,
) -> Result<(), String> {
    let mut guard = state
        .inner
        .lock()
        .map_err(|_| "Failed to lock DepotDownloader state".to_string())?;

    // Clone job_id before getting mutable reference to child (borrow checker)
    let job_id = guard
        .job_id
        .clone()
        .unwrap_or_else(|| "unknown".to_string());

    if let Some(reason) = guard.cancel_refusal() {
        return Err(reason.to_string());
    }

    // Between steps there's no process to stop; the worker gives up when it
    // finds its job ID gone.
    if let Some(child) = guard.child.as_mut() {
        child
            .kill()
            .map_err(|err| format!("Failed to terminate DepotDownloader: {err}"))?;
        child
            .wait()
            .map_err(|err| format!("Failed to await DepotDownloader shutdown: {err}"))?;
    }

    guard.child = None;
    guard.stdin = None;
    guard.job_id = None;
    let staging_dir = guard.staging_dir.take();
    guard.reset_parse_state();

    // Emit "cancelled" (not "exited") so the frontend halts the whole queue
    // rather than auto-advancing to the next job as it does on a normal exit.
    emit_status(&app_handle, "cancelled", None, &job_id);

    // Clean up staging directory on cancellation
    emit_log(
        &app_handle,
        "system",
        "Job cancelled. Cleaning up staging directory.",
        &job_id,
    );
    if let Some(staging_dir) = staging_dir {
        let _ = cleanup_staging_dir(&staging_dir);
    }

    Ok(())
}

#[tauri::command]
pub fn submit_steam_guard_code(
    code: String,
    state: State<'_, DepotRunnerState>,
) -> Result<(), String> {
    let trimmed = code.trim();
    if trimmed.is_empty() {
        return Err("Steam Guard code is empty".to_string());
    }

    let mut guard = state
        .inner
        .lock()
        .map_err(|_| "Failed to lock DepotDownloader state".to_string())?;

    if guard.child.is_none() {
        return Err("DepotDownloader is not running".to_string());
    }

    let Some(stdin) = guard.stdin.as_mut() else {
        return Err("DepotDownloader stdin is unavailable".to_string());
    };

    stdin
        .write_all(trimmed.as_bytes())
        .map_err(|err| format!("Failed to write Steam Guard code: {err}"))?;
    stdin
        .write_all(b"\n")
        .map_err(|err| format!("Failed to submit Steam Guard code: {err}"))?;
    stdin
        .flush()
        .map_err(|err| format!("Failed to flush Steam Guard code: {err}"))?;

    Ok(())
}

fn emit_status(app_handle: &AppHandle, status: &str, code: Option<i32>, job_id: &str) {
    let _ = app_handle.emit(
        "dd:status",
        StatusPayload {
            status: status.to_string(),
            code,
            job_id: job_id.to_string(),
        },
    );
}

fn emit_log(app_handle: &AppHandle, stream: &str, line: &str, job_id: &str) {
    let _ = app_handle.emit(
        "dd:log",
        LogPayload {
            stream: stream.to_string(),
            line: line.to_string(),
            job_id: job_id.to_string(),
        },
    );

    let debug_state = app_handle.state::<DebugConsoleState>();
    if debug_state.enabled() {
        debug_state.write_line(&format!("[{stream}] {line}"));
    }
}

/// Parses a single DepotDownloader stdout line for download-progress signals and
/// emits a `dd:progress` event when the whole-job or current depot percent changes.
///
/// Recognized signals (see DownloadProgress):
/// - `Downloading depot <id> manifest` — phase 1, announces a depot (denominator)
/// - `Depot <id> - Downloaded <n> bytes` — a depot finished
/// - `[progress] ...` — byte counts for the current depot and the whole job
/// - `<NN.NN>% <path>` — per-file progress within the current depot
///
/// Additive and self-contained: it does not interfere with the metadata parser
/// in `maybe_store_build_datetime`.
fn maybe_update_progress(app_handle: &AppHandle, line: &str, job_id: &str) {
    let state = app_handle.state::<DepotRunnerState>();
    let Ok(mut guard) = state.inner.lock() else {
        return;
    };
    if guard.job_id.as_deref() != Some(job_id) {
        return;
    }

    let (changed, depot_completed) = guard.progress.apply_line(line);
    if !changed {
        return;
    }

    let Some(job_percent) = guard.progress.job_percent() else {
        return;
    };
    // Skip identical-percent spam, but always emit on a depot-completion so the
    // N/M counter advances even when the percents are unchanged.
    let percents = (job_percent, guard.progress.current_depot_percent);
    if guard.progress.last_emitted == Some(percents) && !depot_completed {
        return;
    }
    guard.progress.last_emitted = Some(percents);
    let payload = ProgressPayload {
        job_percent,
        completed_depots: guard.progress.completed_depots,
        total_depots: guard.progress.announced_depots.len(),
        depot_percent: guard.progress.current_depot_percent,
        job_id: job_id.to_string(),
    };
    drop(guard);
    let _ = app_handle.emit("dd:progress", payload);
}

/// Emits the "verifying" status when the check after the download starts, then
/// its percent whenever that changes.
fn update_verify_progress(app_handle: &AppHandle, percent: u8, job_id: &str) {
    let state = app_handle.state::<DepotRunnerState>();
    // Held while emitting, like in cancel_depotdownloader, so the status can't
    // arrive after "cancelled".
    let Ok(mut guard) = state.inner.lock() else {
        return;
    };
    if guard.job_id.as_deref() != Some(job_id) || guard.progress.verify_percent == Some(percent) {
        return;
    }
    if guard.progress.verify_percent.is_none() {
        emit_status(app_handle, "verifying", None, job_id);
    }
    guard.progress.verify_percent = Some(percent);
    let _ = app_handle.emit(
        "dd:verify_progress",
        HashProgressPayload { job_id: job_id.to_string(), percent },
    );
}

fn clear_runner_state(state_handle: &Arc<Mutex<RunningJobState>>, job_id: &str) {
    if let Ok(mut guard) = state_handle.lock() {
        if guard.job_id.as_deref() == Some(job_id) {
            guard.job_id = None;
            guard.stdin = None;
            guard.reset_parse_state();
        }
    }
}

fn run_preflight_before_download(
    app_handle: &AppHandle,
    state: &Arc<Mutex<RunningJobState>>,
    job: &JobMetadata,
    job_id: &str,
    staging_dir: &std::path::Path,
) -> Result<(), String> {
    if job.qr_enabled {
        // For QR auth, preflight can't run before download - SteamDB API will be used instead
        return Ok(());
    }

    use std::fs;

    let preflight_dir = staging_dir.join(".preflight");
    if let Err(err) = fs::create_dir_all(&preflight_dir) {
        emit_log(
            app_handle,
            "system",
            &format!("Preflight skipped: {}", err),
            job_id,
        );
        return Ok(());
    }

    let dd_path = resolve_depotdownloader_path(app_handle)?;
    // Point preflight at the same portable-aware account store as the main run.
    let config_dir = crate::output_dir::resolve_config_dir(app_handle)
        .ok()
        .map(|dir| dir.to_string_lossy().into_owned());
    let mut args = build_preflight_args(job, config_dir.as_deref())?;
    args.push("-manifest-only".to_string());

    emit_log(
        app_handle,
        "system",
        "Running preflight to resolve depot metadata...",
        job_id,
    );

    let mut command = Command::new(&dd_path);
    command.args(&args);
    command.current_dir(&preflight_dir);
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());
    command.stdin(Stdio::piped());

    // Hide console window on Windows (skip when --debug is passed)
    #[cfg(windows)]
    {
        let debug_mode = crate::debug_console::debug_console_enabled_static(&app_handle);
        if !debug_mode {
            command.creation_flags(0x08000000); // CREATE_NO_WINDOW
        }
    }

    let mut child = command
        .spawn()
        .map_err(|err| format!("Failed to spawn DepotDownloader preflight: {err}"))?;

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let stdin = child.stdin.take();

    {
        let mut guard = state
            .lock()
            .map_err(|_| "Failed to lock DepotDownloader state".to_string())?;
        if let Err(mut child) = guard.attach_child(job_id, child) {
            // Cancelled while it was starting.
            let _ = child.kill();
            let _ = child.wait();
            let _ = fs::remove_dir_all(&preflight_dir);
            return Ok(());
        }
        guard.stdin = stdin;
        guard.staging_dir = Some(staging_dir.to_path_buf());
    }

    let output_lines: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));

    let stdout_handle = stdout.map(|stream| {
        spawn_preflight_reader(
            app_handle.clone(),
            stream,
            "stdout",
            job_id.to_string(),
            output_lines.clone(),
        )
    });

    let stderr_handle = stderr.map(|stream| {
        spawn_preflight_reader(
            app_handle.clone(),
            stream,
            "stderr",
            job_id.to_string(),
            output_lines.clone(),
        )
    });

    let status = loop {
        let status = {
            let mut guard = state
                .lock()
                .map_err(|_| "Failed to lock DepotDownloader state".to_string())?;

            if guard.job_id.as_deref() != Some(job_id) {
                let _ = fs::remove_dir_all(&preflight_dir);
                return Ok(());
            }

            let Some(child) = guard.child.as_mut() else {
                let _ = fs::remove_dir_all(&preflight_dir);
                return Ok(());
            };

            match child.try_wait() {
                Ok(Some(status)) => {
                    guard.child = None;
                    guard.stdin = None;
                    Some(status)
                }
                Ok(None) => None,
                Err(err) => {
                    guard.child = None;
                    guard.stdin = None;
                    emit_log(
                        app_handle,
                        "system",
                        &format!("Preflight failed to wait: {err}"),
                        job_id,
                    );
                    let _ = fs::remove_dir_all(&preflight_dir);
                    return Ok(());
                }
            }
        };

        if let Some(status) = status {
            break status;
        }

        thread::sleep(Duration::from_millis(100));
    };

    if let Some(handle) = stdout_handle {
        let _ = handle.join();
    }
    if let Some(handle) = stderr_handle {
        let _ = handle.join();
    }

    let lines = output_lines
        .lock()
        .map_err(|_| "Failed to lock preflight output".to_string())?
        .clone();

    let parsed = parse_preflight_output(&lines);

    if !status.success() && parsed.depots.is_empty() {
        emit_log(
            app_handle,
            "system",
            &format!(
                "Preflight failed with exit code {:?}. Continuing without preflight.",
                status.code()
            ),
            job_id,
        );
        let _ = fs::remove_dir_all(&preflight_dir);
        return Ok(());
    }

    if let Ok(mut guard) = state.lock() {
        if guard.job_id.as_deref() == Some(job_id) {
            if let Some(timestamp) = parsed.build_datetime_utc {
                if guard.build_datetime_utc.is_none() {
                    guard.build_datetime_utc = Some(timestamp);
                }
            }

            for depot in parsed.depots {
                if let Some(name) = depot.depot_name {
                    guard.depot_names.insert(depot.depot_id, name);
                }
            }
        }
    }

    let _ = fs::remove_dir_all(&preflight_dir);
    Ok(())
}

/// Parts of DepotDownloader's prompts for a Steam Guard code (by email or from
/// the authenticator app). The prompts end without a line break, so they have to
/// be picked out before the line is finished.
const CODE_PROMPTS: [&str; 3] = [
    "auth code sent to the email at",
    "authentication code sent to your email address",
    "auth code from your authenticator app",
];

fn has_code_prompt(pending: &[u8]) -> bool {
    CODE_PROMPTS.iter().any(|prompt| {
        pending
            .windows(prompt.len())
            .any(|window| window == prompt.as_bytes())
    })
}

fn spawn_log_reader(
    app_handle: AppHandle,
    stream: impl std::io::Read + Send + 'static,
    tag: &str,
    job_id: String,
) -> thread::JoinHandle<()> {
    let stream_name = tag.to_string();
    // Open the diagnostic log before spawning the thread (no-op unless --debug)
    let mut log = DebugLog::new(&app_handle, &format!("dd-{tag}"));

    thread::spawn(move || {
        use std::io::BufReader;

        let mut reader = BufReader::new(stream);
        let mut buffer = [0u8; 1024];
        let mut pending: Vec<u8> = Vec::new();
        let mut prompt_emitted = false;

        debug_log!(log, "=== Log started ===");

        loop {
            let n = match reader.read(&mut buffer) {
                Ok(n) => n,
                Err(e) => {
                    debug_log!(log, "[ERROR] read failed: {e}");
                    break;
                }
            };

            if n == 0 {
                debug_log!(log, "[EOF]");
                break; // EOF
            }

            if log.is_active() {
                let chunk = &buffer[..n];
                let hex: String =
                    chunk.iter().map(|b| format!("{b:02x} ")).collect();
                debug_log!(log, "[RAW {n} bytes] {hex}");
                debug_log!(log, "[UTF8] {}", String::from_utf8_lossy(chunk));
            }

            pending.extend_from_slice(&buffer[..n]);

            while let Some(pos) = pending.iter().position(|&byte| byte == b'\n') {
                let mut line_bytes: Vec<u8> = pending.drain(..=pos).collect();
                if let Some(b'\n') = line_bytes.last() {
                    line_bytes.pop();
                }
                if let Some(b'\r') = line_bytes.last() {
                    line_bytes.pop();
                }
                let line = decode_stream_bytes(&line_bytes);
                debug_log!(log, "[DECODED] {line}");
                if is_progress_line(&line) {
                    match parse_verify_line(&line) {
                        Some(percent) => update_verify_progress(&app_handle, percent, &job_id),
                        None => maybe_update_progress(&app_handle, &line, &job_id),
                    }
                    continue;
                }
                emit_log(&app_handle, &stream_name, &line, &job_id);
                maybe_store_build_datetime(&app_handle, &line, &job_id);
                maybe_update_progress(&app_handle, &line, &job_id);
            }

            if !prompt_emitted && has_code_prompt(&pending) {
                let mut line_bytes = std::mem::take(&mut pending);
                if let Some(b'\r') = line_bytes.last() {
                    line_bytes.pop();
                }
                let line = decode_stream_bytes(&line_bytes);
                emit_log(&app_handle, &stream_name, &line, &job_id);
                prompt_emitted = true;
            }
        }

        if !pending.is_empty() {
            let mut line_bytes = std::mem::take(&mut pending);
            if let Some(b'\r') = line_bytes.last() {
                line_bytes.pop();
            }
            let line = decode_stream_bytes(&line_bytes);
            emit_log(&app_handle, &stream_name, &line, &job_id);
        }
    })
}

fn spawn_preflight_reader(
    app_handle: AppHandle,
    stream: impl std::io::Read + Send + 'static,
    tag: &str,
    job_id: String,
    output: Arc<Mutex<Vec<String>>>,
) -> thread::JoinHandle<()> {
    let stream_name = tag.to_string();
    let mut log = DebugLog::new(&app_handle, &format!("dd-preflight-{tag}"));

    thread::spawn(move || {
        use std::io::BufReader;

        let mut reader = BufReader::new(stream);
        let mut buffer = [0u8; 1024];
        let mut pending: Vec<u8> = Vec::new();
        let mut prompt_emitted = false;

        // Read until EOF (Ok(0)) or a read error.
        while let Ok(n @ 1..) = reader.read(&mut buffer) {
            debug_log!(log, "[RAW {} bytes] {}", n, String::from_utf8_lossy(&buffer[..n]));

            pending.extend_from_slice(&buffer[..n]);

            while let Some(pos) = pending.iter().position(|&byte| byte == b'\n') {
                let mut line_bytes: Vec<u8> = pending.drain(..=pos).collect();
                if let Some(b'\n') = line_bytes.last() {
                    line_bytes.pop();
                }
                if let Some(b'\r') = line_bytes.last() {
                    line_bytes.pop();
                }
                let line = decode_stream_bytes(&line_bytes);
                if let Ok(mut guard) = output.lock() {
                    guard.push(line.clone());
                }
                emit_log(&app_handle, &stream_name, &line, &job_id);
            }

            if !prompt_emitted && has_code_prompt(&pending) {
                let mut line_bytes = std::mem::take(&mut pending);
                if let Some(b'\r') = line_bytes.last() {
                    line_bytes.pop();
                }
                let line = decode_stream_bytes(&line_bytes);
                if let Ok(mut guard) = output.lock() {
                    guard.push(line.clone());
                }
                emit_log(&app_handle, &stream_name, &line, &job_id);
                prompt_emitted = true;
            }
        }

        if !pending.is_empty() {
            let mut line_bytes = std::mem::take(&mut pending);
            if let Some(b'\r') = line_bytes.last() {
                line_bytes.pop();
            }
            let line = decode_stream_bytes(&line_bytes);
            if let Ok(mut guard) = output.lock() {
                guard.push(line.clone());
            }
            emit_log(&app_handle, &stream_name, &line, &job_id);
        }
    })
}

fn decode_stream_bytes(bytes: &[u8]) -> String {
    #[cfg(windows)]
    {
        decode_console_bytes(bytes)
    }
    #[cfg(not(windows))]
    {
        String::from_utf8_lossy(bytes).to_string()
    }
}

fn maybe_store_build_datetime(app_handle: &AppHandle, line: &str, job_id: &str) {
    static DEPOT_MANIFEST_RE: OnceLock<Regex> = OnceLock::new();
    static DEPOT_RE: OnceLock<Regex> = OnceLock::new();
    static DEPOT_NAME_RE: OnceLock<Regex> = OnceLock::new();
    static DEPOT_DLCAPPID_RE: OnceLock<Regex> = OnceLock::new();
    static APPINFO_NAME_RE: OnceLock<Regex> = OnceLock::new();
    static MANIFEST_CREATIONTIME_RE: OnceLock<Regex> = OnceLock::new();

    let depot_manifest = DEPOT_MANIFEST_RE.get_or_init(|| {
        Regex::new(r"[Dd]epot\s+(\d+)\s*[-–]\s*[Mm]anifest\s+(\d+)").unwrap()
    });
    let depot = DEPOT_RE.get_or_init(|| {
        Regex::new(r"[Dd]epot\s+(\d+)").unwrap()
    });
    let depot_name = DEPOT_NAME_RE.get_or_init(|| {
        Regex::new(r#"[Dd]epot\s+(\d+)\s+"([^"]+)""#).unwrap()
    });
    let depot_dlcappid = DEPOT_DLCAPPID_RE.get_or_init(|| {
        Regex::new(r"[Dd]epot\s+(\d+)\s+dlcappid\s+(\d+)").unwrap()
    });
    let appinfo_name = APPINFO_NAME_RE.get_or_init(|| {
        Regex::new(r#""name"\s+"([^"]+)""#).unwrap()
    });
    let manifest_creationtime = MANIFEST_CREATIONTIME_RE.get_or_init(|| {
        Regex::new(r"(?i)Manifest\s+(\d+)\s+\((.+?)\)").unwrap()
    });

    if let Ok(mut guard) = app_handle.state::<DepotRunnerState>().inner.lock() {
        if guard.job_id.as_deref() != Some(job_id) {
            return;
        }

        if let Some(depot_id) = parse_branch_fallback(line) {
            guard.branch_fallback_depots.insert(depot_id);
            return;
        }

        if let Some(count) = parse_failed_links(line) {
            guard.failed_links = count;
            return;
        }

        if let Some(depot_id) = parse_unavailable_depot(line) {
            guard.unavailable_depots.insert(depot_id);
            return;
        }

        // Track depot names: Depot 12345 "Depot Name"
        if let Some(caps) = depot_name.captures(line) {
            if let (Some(depot_id), Some(name)) = (
                caps.get(1).map(|m| m.as_str().to_string()),
                caps.get(2).map(|m| m.as_str().to_string()),
            ) {
                debug_eprintln!("[DOWNLOAD] Found depot name: {} -> {}", depot_id, name);
                guard.depot_names.insert(depot_id.clone(), name);
                guard.last_depot_mentioned = Some(depot_id);
                return;
            }
        }

        // Track depot dlcappids: Depot 12345 dlcappid 67890
        if let Some(caps) = depot_dlcappid.captures(line) {
            if let (Some(depot_id), Some(dlcappid)) = (
                caps.get(1).map(|m| m.as_str().to_string()),
                caps.get(2).map(|m| m.as_str().to_string()),
            ) {
                guard.depot_dlcappids.insert(depot_id.clone(), dlcappid);
                guard.last_depot_mentioned = Some(depot_id);
                return;
            }
        }

        // Track depot-manifest pairs
        if let Some(caps) = depot_manifest.captures(line) {
            if let (Some(depot_id), Some(manifest_id)) = (
                caps.get(1).map(|m| m.as_str().to_string()),
                caps.get(2).map(|m| m.as_str().to_string()),
            ) {
                guard.manifest_to_depot.insert(manifest_id, depot_id.clone());
                guard.last_depot_mentioned = Some(depot_id);
                return;
            }
        }

        // Track appinfo name field (when in depot context)
        if let Some(caps) = appinfo_name.captures(line) {
            if let Some(depot_id) = guard.last_depot_mentioned.clone() {
                let name = caps.get(1).map(|m| m.as_str().to_string()).unwrap();
                debug_eprintln!("[DOWNLOAD] Found depot name (appinfo): {} -> {}", depot_id, name);
                guard.depot_names.insert(depot_id, name);
            }
        }

        // Track standalone depot mentions
        if let Some(caps) = depot.captures(line) {
            if let Some(depot_id) = caps.get(1).map(|m| m.as_str().to_string()) {
                guard.last_depot_mentioned = Some(depot_id);
            }
        }

        // Check for timeupdated (build release date) - captures for fallback if SteamDB fails
        static TIMEUPDATED_ONLY_RE: OnceLock<Regex> = OnceLock::new();
        let timeupdated_only = TIMEUPDATED_ONLY_RE.get_or_init(|| {
            Regex::new(r"(?i)timeupdated[^0-9]*(\d{9,})").unwrap()
        });
        if let Some(caps) = timeupdated_only.captures(line) {
            if let Some(epoch_str) = caps.get(1).map(|m| m.as_str()) {
                if let Some(timestamp) = parse_epoch_timestamp(Some(epoch_str)) {
                    guard.build_datetime_utc = Some(timestamp);
                    return;
                }
            }
        }

        // Capture manifest timestamps (for per-depot tracking as fallback)
        if let Some(caps) = manifest_creationtime.captures(line) {
            if let (Some(manifest_id), Some(datetime_str)) = (
                caps.get(1).map(|m| m.as_str().to_string()),
                caps.get(2).map(|m| m.as_str()),
            ) {
                if let Some(timestamp) = parse_datetime_string(datetime_str) {
                    guard.manifest_timestamps.insert(manifest_id.clone(), timestamp);

                    if let Some(depot_id) = guard.manifest_to_depot.get(&manifest_id).cloned() {
                        guard.depot_timestamps.insert(depot_id, timestamp);
                    }
                }
            }
        }

        // FALLBACK: If no timeupdated was found yet, try other app-level timestamp patterns
        // (but NOT manifest creation times - those are only for per-depot tracking)
        if guard.build_datetime_utc.is_none() {
            // Check for lastupdated or builddate patterns
            static LASTUPDATED_ONLY_RE: OnceLock<Regex> = OnceLock::new();
            static BUILDDATE_ONLY_RE: OnceLock<Regex> = OnceLock::new();
            let lastupdated_only = LASTUPDATED_ONLY_RE.get_or_init(|| {
                Regex::new(r"(?i)last\s*updated[^0-9]*(\d{9,})").unwrap()
            });
            let builddate_only = BUILDDATE_ONLY_RE.get_or_init(|| {
                Regex::new(r"(?i)build(?:_|\s)*date[^0-9]*(\d{9,})").unwrap()
            });

            if let Some(caps) = lastupdated_only.captures(line) {
                if let Some(timestamp) = parse_epoch_timestamp(caps.get(1).map(|m| m.as_str())) {
                    guard.build_datetime_utc = Some(timestamp);
                }
            } else if let Some(caps) = builddate_only.captures(line) {
                if let Some(timestamp) = parse_epoch_timestamp(caps.get(1).map(|m| m.as_str())) {
                    guard.build_datetime_utc = Some(timestamp);
                }
            }
        }
    }
}

/// Parse a datetime string in various formats (.NET DateTime, ISO, etc.)
fn parse_datetime_string(datetime_str: &str) -> Option<DateTime<Utc>> {
    static ISO_RE: OnceLock<Regex> = OnceLock::new();
    static DOTNET_DATETIME_RE: OnceLock<Regex> = OnceLock::new();

    let iso = ISO_RE.get_or_init(|| {
        Regex::new(r"(?i)(\d{4}-\d{2}-\d{2})[ T](\d{2}:\d{2}:\d{2})(?:\s*UTC|Z)?").unwrap()
    });
    let dotnet_datetime = DOTNET_DATETIME_RE.get_or_init(|| {
        Regex::new(r"(\d{1,2})/(\d{1,2})/(\d{4})\s+(\d{1,2}):(\d{2}):(\d{2})(?:\s*([AP]M))?").unwrap()
    });

    // Try .NET DateTime format first (most common)
    if let Some(parsed) = parse_dotnet_datetime_str(datetime_str, dotnet_datetime) {
        return Some(parsed);
    }

    // Try ISO format
    if let Some(iso_caps) = iso.captures(datetime_str) {
        if let Some(parsed) = parse_iso_datetime(
            iso_caps.get(1).map(|m| m.as_str()),
            iso_caps.get(2).map(|m| m.as_str()),
        ) {
            return Some(parsed);
        }
    }

    None
}

fn parse_epoch_timestamp(value: Option<&str>) -> Option<DateTime<Utc>> {
    let seconds: i64 = value?.trim().parse().ok()?;
    Utc.timestamp_opt(seconds, 0).single()
}

fn parse_iso_datetime(date: Option<&str>, time: Option<&str>) -> Option<DateTime<Utc>> {
    let date = date?;
    let time = time?;
    let combined = format!("{} {}", date.trim(), time.trim());
    let parsed = NaiveDateTime::parse_from_str(&combined, "%Y-%m-%d %H:%M:%S").ok()?;
    Some(DateTime::from_naive_utc_and_offset(parsed, Utc))
}

fn parse_dotnet_datetime_str(text: &str, pattern: &Regex) -> Option<DateTime<Utc>> {
    let caps = pattern.captures(text)?;

    let month: u32 = caps.get(1)?.as_str().parse().ok()?;
    let day: u32 = caps.get(2)?.as_str().parse().ok()?;
    let year: i32 = caps.get(3)?.as_str().parse().ok()?;
    let mut hour: u32 = caps.get(4)?.as_str().parse().ok()?;
    let minute: u32 = caps.get(5)?.as_str().parse().ok()?;
    let second: u32 = caps.get(6)?.as_str().parse().ok()?;

    // Handle AM/PM if present
    if let Some(ampm) = caps.get(7) {
        let ampm_str = ampm.as_str();
        if ampm_str.eq_ignore_ascii_case("PM") && hour < 12 {
            hour += 12;
        } else if ampm_str.eq_ignore_ascii_case("AM") && hour == 12 {
            hour = 0;
        }
    }

    // Create NaiveDateTime
    let naive = NaiveDateTime::new(
        chrono::NaiveDate::from_ymd_opt(year, month, day)?,
        chrono::NaiveTime::from_hms_opt(hour, minute, second)?,
    );

    Some(DateTime::from_naive_utc_and_offset(naive, Utc))
}

#[cfg(windows)]
pub(crate) fn decode_console_bytes(buf: &[u8]) -> String {
    // .NET pipes stdout as UTF-8 when there is no console attached.
    // Try UTF-8 first; only fall back to the Windows console codepage
    // for legacy programs that emit OEM-encoded bytes.
    if let Ok(s) = std::str::from_utf8(buf) {
        return s.to_string();
    }

    use codepage_strings::Coding;
    use windows_sys::Win32::{Globalization::GetOEMCP, System::Console::GetConsoleOutputCP};

    let mut candidates = Vec::new();
    let output_cp = unsafe { GetConsoleOutputCP() } as u16;
    if output_cp != 0 {
        candidates.push(output_cp);
    }

    let oem_cp = unsafe { GetOEMCP() } as u16;
    if oem_cp != 0 && !candidates.contains(&oem_cp) {
        candidates.push(oem_cp);
    }

    for fallback_cp in [437u16, 850u16, 1252u16] {
        if !candidates.contains(&fallback_cp) {
            candidates.push(fallback_cp);
        }
    }

    for codepage in candidates {
        if let Ok(coding) = Coding::new(codepage) {
            return coding.decode_lossy(buf).into_owned();
        }
    }

    String::from_utf8_lossy(buf).into_owned()
}

#[cfg(unix)]
fn is_executable(path: &PathBuf) -> bool {
    use std::os::unix::fs::PermissionsExt;

    std::fs::metadata(path)
        .map(|meta| meta.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}

#[cfg(windows)]
fn is_executable(path: &PathBuf) -> bool {
    path.is_file()
}

#[cfg(test)]
mod tests {
    use super::{
        depot_sort_key, is_stale_build, map_os_selection, select_primary_depot, DepotInfo,
        is_progress_line, parse_progress_line, parse_verify_line, DepotRunnerState, DownloadProgress,
        has_code_prompt,
    };

    #[test]
    fn code_prompts_are_recognized_without_a_line_break() {
        for prompt in [
            "STEAM GUARD! Please enter the auth code sent to the email at a***@b.com: ",
            "STEAM GUARD! Please enter your 2-factor auth code from your authenticator app: ",
            "Please enter your 2 factor auth code from your authenticator app: ",
            "Please enter the authentication code sent to your email address: ",
        ] {
            assert!(has_code_prompt(prompt.as_bytes()), "{prompt}");
        }
        assert!(!has_code_prompt(b"Logging 'user' into Steam3..."));
        assert!(!has_code_prompt(
            b"STEAM GUARD! Use the Steam Mobile App to confirm your sign in..."
        ));
    }

    #[test]
    fn depot_name_ladder() {
        use super::{resolve_depot_name, DepotNameInputs};
        let names = |id: &str| match id {
            "228980" => Some("Steamworks Common Redistributables".to_string()),
            "2379790" => Some("Balatro DLC".to_string()),
            _ => None,
        };
        let base = DepotNameInputs {
            depot_id: "1",
            is_primary: false,
            shared_owner: None,
            dlcappid: None,
            parsed_name: None,
            game_name: "Crimson Desert Enhanced",
        };
        let run = |i: DepotNameInputs, online: bool| {
            let mut lookup = |id: &str| if online { names(id) } else { None };
            resolve_depot_name(&i, &mut lookup)
        };

        // 1. Primary wins over everything.
        assert_eq!(
            run(DepotNameInputs { is_primary: true, parsed_name: Some("X"), ..base }, true),
            "Crimson Desert Enhanced"
        );
        // 2. Shared depot -> owner app name.
        assert_eq!(
            run(DepotNameInputs { shared_owner: Some("228980"), ..base }, true),
            "Steamworks Common Redistributables"
        );
        // 3. DLC depot -> DLC app name.
        assert_eq!(run(DepotNameInputs { dlcappid: Some("2379790"), ..base }, true), "Balatro DLC");
        // 4. A real parsed name is used when lookups fail.
        assert_eq!(
            run(DepotNameInputs { parsed_name: Some("Soundtrack"), ..base }, false),
            "Soundtrack"
        );
        // 4. Regression (Crimson Desert log): redist 228989 printed as
        //    "<game> - windows". Offline, that must not become its name.
        assert_eq!(
            run(
                DepotNameInputs {
                    depot_id: "228989",
                    shared_owner: Some("228980"),
                    parsed_name: Some("Crimson Desert Enhanced - windows"),
                    ..base
                },
                false
            ),
            "depot_228989"
        );
        // 5. Nothing usable.
        assert_eq!(run(base, false), "depot_1");
    }

    #[test]
    fn game_name_echo_detection() {
        use super::is_game_name_echo;
        assert!(is_game_name_echo("Game", "Game"));
        assert!(is_game_name_echo("Game - windows", "Game"));
        assert!(is_game_name_echo("Game - windows,linux", "Game"));
        assert!(!is_game_name_echo("Game - Soundtrack", "Game"));
        assert!(!is_game_name_echo("Game Demo", "Game"));
        assert!(!is_game_name_echo("Other - windows", "Game"));
    }

    #[test]
    fn depot_selection_args_shapes() {
        use super::{depot_selection_args, JobMetadata};
        let job = |depots: &[&str], manifests: &[&str]| -> JobMetadata {
            serde_json::from_value(serde_json::json!({
                "appId": "1", "os": "Windows x64", "branch": "public",
                "username": "", "password": "", "qrEnabled": false,
                "depotIds": depots, "manifestIds": manifests
            }))
            .unwrap()
        };
        assert!(depot_selection_args(&job(&[], &[])).unwrap().is_empty());
        assert_eq!(
            depot_selection_args(&job(&["3321461", "3321465"], &[])).unwrap(),
            vec!["-depot", "3321461", "3321465"]
        );
        assert_eq!(
            depot_selection_args(&job(&["1", "2"], &["5", "6"])).unwrap(),
            vec!["-depot", "1", "2", "-manifest", "5", "6"]
        );
        assert_eq!(
            depot_selection_args(&job(&["3321461"], &["6937953032300562656"])).unwrap(),
            vec!["-depot", "3321461", "-manifest", "6937953032300562656"]
        );
        // Mixed pinned/unpinned is rejected (DD needs one -manifest per -depot).
        assert!(depot_selection_args(&job(&["1", "2"], &["5", ""])).is_err());
        // Junk never reaches DD's argv.
        assert!(depot_selection_args(&job(&["12 -debug"], &[])).is_err());
        assert!(depot_selection_args(&job(&["1"], &["abc"])).is_err());
    }

    #[test]
    fn pinned_build_label_priority() {
        use super::resolve_pinned_build_id;
        use chrono::TimeZone;
        let created = chrono::Utc.with_ymd_and_hms(2025, 2, 24, 17, 0, 0).unwrap();
        let history = || {
            Some(vec![(
                "17459173".to_string(),
                chrono::Utc.with_ymd_and_hms(2025, 2, 24, 18, 21, 58).unwrap(),
            )])
        };
        assert_eq!(resolve_pinned_build_id("16541019", Some(created), history, Some("9")).label, "16541019");
        assert_eq!(resolve_pinned_build_id("", Some(created), history, Some("9")).label, "17459173");
        assert_eq!(resolve_pinned_build_id("", Some(created), || None, Some("9")).label, "Manifest9");
        assert_eq!(resolve_pinned_build_id("", None, history, Some("9")).label, "Manifest9");
    }

    #[test]
    fn language_arg_only_for_valid_non_default_codes() {
        use super::{language_arg, JobMetadata};
        let job = |lang: &str| {
            serde_json::from_value::<JobMetadata>(serde_json::json!({
                "appId": "1", "os": "Windows x64", "branch": "public",
                "username": "", "password": "", "qrEnabled": false, "language": lang
            }))
            .unwrap()
        };
        assert_eq!(language_arg(&job("german")).as_deref(), Some("german"));
        assert_eq!(language_arg(&job("SChinese")).as_deref(), Some("schinese"));
        assert_eq!(language_arg(&job("english")), None);
        assert_eq!(language_arg(&job("")), None);
        // Anything that isn't a plain code is dropped, never passed through.
        assert_eq!(language_arg(&job("german -debug")), None);
        // Older frontends that don't send the field still deserialize.
        let legacy: JobMetadata = serde_json::from_value(serde_json::json!({
            "appId": "1", "os": "Windows x64", "branch": "public",
            "username": "", "password": "", "qrEnabled": false
        }))
        .unwrap();
        assert_eq!(language_arg(&legacy), None);
    }

    #[test]
    fn classify_dlc_crimson_desert() {
        // Real Crimson Desert shape: 3 listed DLC have no depots (unlock only),
        // 5001840 has windows+mac depots, 4783050 has a depot but isn't listed.
        use super::{classify_dlc, parse_unavailable_depot, DlcOutcome};
        use crate::steamcmd_api::DlcCatalog;
        use std::collections::HashMap;

        assert_eq!(
            parse_unavailable_depot("Depot 4783050 is not available from this account.").as_deref(),
            Some("4783050")
        );

        let catalog = DlcCatalog {
            dlc_appids: ["4024620", "4024630", "4193060", "5001840"].map(String::from).to_vec(),
            depot_dlc: HashMap::from([
                ("4783050".to_string(), "4783050".to_string()),
                ("5001841".to_string(), "5001840".to_string()),
                ("5001842".to_string(), "5001840".to_string()),
            ]),
            depot_oslist: HashMap::from([
                ("4783050".to_string(), "windows".to_string()),
                ("5001841".to_string(), "windows".to_string()),
                ("5001842".to_string(), "macos".to_string()),
            ]),
        };
        let downloaded = vec!["228989".to_string(), "3321461".to_string()];

        let got: Vec<(String, DlcOutcome)> = classify_dlc(&catalog, &downloaded, "windows")
            .into_iter()
            .map(|s| (s.dlc_appid, s.outcome))
            .collect();
        assert_eq!(
            got,
            vec![
                ("4024620".into(), DlcOutcome::NoFiles),
                ("4024630".into(), DlcOutcome::NoFiles),
                ("4193060".into(), DlcOutcome::NoFiles),
                ("5001840".into(), DlcOutcome::NotOwned),
                ("4783050".into(), DlcOutcome::NotOwned),
            ]
        );

        // Owned on Windows -> included; for Linux the same DLC is other-platform.
        let downloaded = vec!["3321461".to_string(), "5001841".to_string()];
        assert_eq!(classify_dlc(&catalog, &downloaded, "windows")[3].outcome, DlcOutcome::Included);
        assert_eq!(classify_dlc(&catalog, &[], "linux")[3].outcome, DlcOutcome::OtherPlatform);
    }

    #[test]
    fn parses_dd_branch_fallback_warning() {
        let line = r#"Warning: Depot 3321461 does not have branch named "beta". Trying public branch."#;
        assert_eq!(super::parse_branch_fallback(line).as_deref(), Some("3321461"));
        assert_eq!(super::parse_branch_fallback("Downloading depot 3321461"), None);
    }

    #[test]
    fn parses_dd_failed_links_warning() {
        let line = "Warning: 6 symbolic links could not be created, so those files are empty or missing. First problem: bin/a: denied";
        assert_eq!(super::parse_failed_links(line), Some(6));
        assert_eq!(super::parse_failed_links("Created 6 of 6 symbolic links"), None);
        assert!(super::failed_links_warning(6, true).contains("Developer Mode"));
        assert!(!super::failed_links_warning(6, false).contains("Windows"));
    }

    #[test]
    fn branch_delivery_classification() {
        use super::{classify_branch_delivery, BranchDelivery};
        use std::collections::HashSet;
        let ids = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let set = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<HashSet<_>>();
        let is_game = |id: &str| id != "228989" && id != "228990";
        let downloaded = ids(&["228989", "228990", "3321461", "3321462"]);

        // Public never "falls back".
        assert_eq!(
            classify_branch_delivery("public", &downloaded, &set(&["3321461"]), is_game),
            BranchDelivery::AsRequested
        );
        // Only redists fell back (they always do on a beta): fine.
        assert_eq!(
            classify_branch_delivery("beta", &downloaded, &set(&["228989", "228990"]), is_game),
            BranchDelivery::AsRequested
        );
        // One game depot from public: partial, logged, job continues.
        assert_eq!(
            classify_branch_delivery("beta", &downloaded, &set(&["228989", "3321462"]), is_game),
            BranchDelivery::Partial(vec!["3321462".to_string()])
        );
        // Every game depot from public: the branch was never delivered.
        assert_eq!(
            classify_branch_delivery(
                "beta",
                &downloaded,
                &set(&["228989", "228990", "3321461", "3321462"]),
                is_game
            ),
            BranchDelivery::FellBackEntirely
        );
    }

    #[test]
    fn branch_check_ignores_dlc_depots() {
        // Dagon (1481400) on a beta with a wrong password: the game depot falls
        // back to public, while its DLC depot (listed under DLC app 1722010)
        // comes from public silently. Counting the DLC as delivered made this
        // look partial, so public content was packed under the beta's name.
        use super::{classify_branch_delivery, is_dlc_depot, BranchDelivery};
        use std::collections::{HashMap, HashSet};
        let dlcappids = HashMap::from([
            ("1722010".to_string(), "1722010".to_string()),
            ("1481401".to_string(), "1481400".to_string()),
        ]);
        assert!(is_dlc_depot(&dlcappids, "1722010", "1481400"));
        // A dlcappid equal to the game's own appid is a base-game depot.
        assert!(!is_dlc_depot(&dlcappids, "1481401", "1481400"));
        assert!(!is_dlc_depot(&dlcappids, "228990", "1481400"));

        let downloaded: Vec<String> = ["1481401", "1722010", "228990"].map(String::from).to_vec();
        let is_game = |d: &str| d != "228990" && !is_dlc_depot(&dlcappids, d, "1481400");
        let fell_back = HashSet::from(["1481401".to_string(), "228990".to_string()]);
        assert_eq!(
            classify_branch_delivery("beta", &downloaded, &fell_back, is_game),
            BranchDelivery::FellBackEntirely
        );
        assert_eq!(
            classify_branch_delivery("beta", &downloaded, &HashSet::new(), is_game),
            BranchDelivery::AsRequested
        );
    }

    #[test]
    fn collision_log_samples_and_counts() {
        use crate::job_finalization::DepotCollision;
        assert!(super::describe_depot_collisions(&[]).is_empty());

        let files: Vec<String> = (0..12).map(|i| format!("Game/file{i:02}")).collect();
        let lines = super::describe_depot_collisions(&[DepotCollision {
            depot_id: "2593343".into(),
            files,
        }]);
        assert!(lines[0].contains("depot 2593343 replaced 12 file(s)"));
        assert_eq!(lines.len(), 1 + 10 + 1);
        assert_eq!(lines.last().unwrap(), "  ...and 2 more");
    }

    #[test]
    fn compression_summary_formats_sizes_time_and_ratio() {
        use super::{compression_summary, format_bytes, format_elapsed, CompressionResult};
        use crate::zip_runner::CompressionLevel;
        use std::time::Duration;
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(1536), "1.5 KiB");
        assert_eq!(format_bytes(152_629_646_026), "142.1 GiB");
        assert_eq!(format_elapsed(Duration::from_secs(9)), "9s");
        assert_eq!(format_elapsed(Duration::from_secs(125)), "2m 05s");
        assert_eq!(format_elapsed(Duration::from_secs(3 * 3600 + 7 * 60 + 4)), "3h 07m 04s");

        let r = CompressionResult {
            archive_path: "/o/x.7z".into(),
            source_bytes: 1000 * 1024 * 1024,
            archive_bytes: 250 * 1024 * 1024,
            elapsed: Duration::from_secs(125),
        };
        assert_eq!(
            compression_summary(CompressionLevel::Normal, &r),
            "Compression summary: Normal level, 2m 05s, 1000.0 MiB -> 250.0 MiB (25.0% of original, 75.0% saved)"
        );
    }

    #[test]
    fn archive_output_bytes_counts_split_volumes() {
        let dir = std::env::temp_dir().join(format!(
            "omnipacker_sizes_{}",
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        for (name, len) in [("g.7z.001", 100), ("g.7z.002", 50), ("g.7z.txt", 999), ("other.7z.001", 7)] {
            std::fs::write(dir.join(name), vec![0u8; len]).unwrap();
        }
        assert_eq!(super::archive_output_bytes(&dir.join("g.7z")), 150);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn split_volumes_are_ordered_by_number() {
        let dir = std::env::temp_dir().join(format!(
            "omnipacker_volumes_{}",
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        for name in ["g.7z.1000", "g.7z.999", "g.7z.001", "g.7z.sha256", "g.7z.", "g.7z.01a"] {
            std::fs::write(dir.join(name), b"x").unwrap();
        }
        assert_eq!(
            super::split_volumes(&dir.join("g.7z")),
            vec![dir.join("g.7z.001"), dir.join("g.7z.999"), dir.join("g.7z.1000")]
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn only_a_lone_volume_is_renamed() {
        let dir = std::env::temp_dir().join(format!(
            "omnipacker_lone_{}",
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        for name in ["one.7z.001", "two.7z.001", "two.7z.002", "taken.7z.001"] {
            std::fs::write(dir.join(name), b"part").unwrap();
        }
        std::fs::write(dir.join("taken.7z"), b"other").unwrap();
        let rename = |name: &str| super::rename_lone_volume(&dir.join(name)).unwrap();

        assert!(rename("one.7z"));
        assert_eq!(std::fs::read(dir.join("one.7z")).unwrap(), b"part");
        assert!(!dir.join("one.7z.001").exists());

        assert!(!rename("two.7z"));
        assert!(dir.join("two.7z.001").exists() && !dir.join("two.7z").exists());

        assert!(!rename("taken.7z"));
        assert_eq!(std::fs::read(dir.join("taken.7z")).unwrap(), b"other");
        assert!(dir.join("taken.7z.001").exists());

        assert!(!rename("missing.7z"));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn stale_build_only_when_latest_is_newer() {
        // Lantern of the Laughless Saint: downloaded 24812169 while public moved on.
        assert!(is_stale_build("24812169", "25446194"));
        assert!(!is_stale_build("25446194", "25446194"));
        // Mirror lagging behind Steam: not a stale download.
        assert!(!is_stale_build("25446194", "24812169"));
        // Unparseable IDs never warn.
        assert!(!is_stale_build("", "25446194"));
        assert!(!is_stale_build("abc", "25446194"));
    }

    fn depot(id: &str, dlcappid: Option<&str>) -> DepotInfo {
        DepotInfo {
            depot_id: id.to_string(),
            depot_name: format!("depot_{id}"),
            manifest_id: "1".to_string(),
            manifest_id_used: None,
            dlcappid: dlcappid.map(str::to_string),
        }
    }

    fn sorted(mut ids: Vec<&str>) -> Vec<&str> {
        ids.sort_by_key(|id| depot_sort_key(id));
        ids
    }

    #[test]
    fn depot_sort_is_numeric_not_lexical() {
        // Lexically "1056760" < "227302"; numerically the base depot comes first.
        assert_eq!(
            sorted(vec!["1056760", "228989", "227302", ".DepotDownloader"]),
            vec!["227302", "228989", "1056760", ".DepotDownloader"]
        );
    }

    #[test]
    fn primary_skips_dlc_depot_listed_first() {
        // Regression: shaped like Euro Truck Simulator 2 (227300), whose DLC
        // depots carry a dlcappid pointing at the DLC app. A DLC depot that
        // happened to be enumerated first used to become the primary depot.
        let depots = vec![
            depot("228989", None),             // VC++ 2022 redist (shared)
            depot("1056760", Some("1056760")), // DLC
            depot("227302", None),             // base game (windows)
        ];
        let shared = |id: &str| id == "228989";
        assert_eq!(select_primary_depot(&depots, "227300", shared), "227302");
    }

    #[test]
    fn primary_falls_back_when_every_non_shared_depot_is_dlc() {
        let depots = vec![depot("228989", None), depot("1056760", Some("1056760"))];
        let shared = |id: &str| id == "228989";
        assert_eq!(select_primary_depot(&depots, "227300", shared), "1056760");
    }

    #[test]
    fn primary_treats_self_referencing_dlcappid_as_base_game() {
        let depots = vec![depot("500", Some("999")), depot("501", Some("400"))];
        assert_eq!(select_primary_depot(&depots, "400", |_| false), "501");
    }

    #[test]
    fn primary_uses_first_depot_when_all_shared_or_empty() {
        let depots = vec![depot("228989", None), depot("228990", None)];
        assert_eq!(select_primary_depot(&depots, "1", |_| true), "228989");
        assert_eq!(select_primary_depot(&[], "1", |_| true), "");
    }

    #[test]
    fn cancel_works_between_steps_but_not_after_the_download() {
        let state = DepotRunnerState::new();
        let mut guard = state.inner.lock().unwrap();
        assert!(guard.cancel_refusal().is_some(), "no job");

        guard.job_id = Some("job".into());
        assert!(guard.cancel_refusal().is_none(), "before the download");

        guard.download_started = true;
        assert!(guard.cancel_refusal().is_some(), "finalizing");
    }

    #[test]
    fn a_new_job_forgets_the_last_staging_folder() {
        let state = DepotRunnerState::new();
        let mut guard = state.inner.lock().unwrap();
        guard.staging_dir = Some("last-job".into());
        guard.download_started = true;

        guard.begin_job("next".into());

        assert!(guard.staging_dir.is_none());
        assert!(guard.cancel_refusal().is_none());
    }

    #[test]
    fn a_cancelled_job_does_not_get_its_new_process_attached() {
        // Any program will do; this one is the test binary only listing tests.
        let spawn = || {
            std::process::Command::new(std::env::current_exe().unwrap())
                .arg("--list")
                .stdout(std::process::Stdio::null())
                .spawn()
                .unwrap()
        };
        let state = DepotRunnerState::new();
        let mut guard = state.inner.lock().unwrap();

        let mut cancelled = guard.attach_child("job", spawn()).unwrap_err();
        cancelled.wait().unwrap();
        assert!(guard.child.is_none() && guard.job_id.is_none());

        guard.job_id = Some("job".into());
        assert!(guard.attach_child("job", spawn()).is_ok());
        guard.child.take().unwrap().wait().unwrap();
    }

    #[test]
    fn reset_parse_state_clears_every_accumulator() {
        // Regression: depot_names (and manifest_timestamps) were never cleared
        // between jobs, so names parsed from job N's output could leak into
        // job N+1's metadata derivation via the naming fallback ladder.
        let state = DepotRunnerState::new();
        {
            let mut guard = state.inner.lock().unwrap();
            guard.build_datetime_utc = Some(chrono::Utc::now());
            guard.depot_timestamps.insert("1".into(), chrono::Utc::now());
            guard.manifest_to_depot.insert("m1".into(), "1".into());
            guard.manifest_timestamps.insert("m1".into(), chrono::Utc::now());
            guard.depot_names.insert("1".into(), "Stale Name".into());
            guard.depot_dlcappids.insert("1".into(), "42".into());
            guard.last_depot_mentioned = Some("1".into());
            guard.progress.apply_line("Downloading depot 1 manifest 111");
            guard.progress.verify_percent = Some(100);

            guard.reset_parse_state();

            assert!(guard.progress.verify_percent.is_none());
            assert!(guard.build_datetime_utc.is_none());
            assert!(guard.depot_timestamps.is_empty());
            assert!(guard.manifest_to_depot.is_empty());
            assert!(guard.manifest_timestamps.is_empty());
            assert!(guard.depot_names.is_empty(), "depot_names must not leak across jobs");
            assert!(guard.depot_dlcappids.is_empty());
            assert!(guard.last_depot_mentioned.is_none());
            assert_eq!(guard.progress.job_percent(), None, "progress must reset");
        }
    }

    #[test]
    fn progress_unknown_until_a_depot_is_announced() {
        let mut p = DownloadProgress::default();
        // A stray percent line before any manifest announce: no denominator yet.
        let (changed, _) = p.apply_line(" 50.00% depots/x/file");
        assert!(changed); // percent recorded
        assert_eq!(p.job_percent(), None);
    }

    #[test]
    fn announced_depots_keep_steam_order() {
        let mut p = DownloadProgress::default();
        for id in ["233", "234", "221", "234", "224"] {
            p.apply_line(&format!("Downloading depot {id} manifest"));
        }
        assert_eq!(p.announced_depots, ["233", "234", "221", "224"]);
    }

    #[test]
    fn progress_counts_announced_depots_as_denominator() {
        let mut p = DownloadProgress::default();
        p.apply_line("Downloading depot 228984 manifest 111");
        p.apply_line("Downloading depot 2379781 manifest 222");
        // Re-announcing the same depot must not double-count.
        let (changed, _) = p.apply_line("Downloading depot 228984 manifest 111");
        assert!(!changed);
        assert_eq!(p.announced_depots.len(), 2);
        // Nothing downloaded yet -> 0%.
        assert_eq!(p.job_percent(), Some(0));
    }

    #[test]
    fn progress_whole_job_percent_across_two_depots() {
        let mut p = DownloadProgress::default();
        p.apply_line("Downloading depot 228984 manifest 111");
        p.apply_line("Downloading depot 2379781 manifest 222");

        // First depot at 50% -> (0*100 + 50)/2 = 25.
        p.apply_line(" 50.00% depots/228984/file");
        assert_eq!(p.job_percent(), Some(25));

        // First depot done -> (1*100 + 0)/2 = 50, and percent resets.
        let (_, completed) = p.apply_line("Depot 228984 - Downloaded 13436144 bytes (13742505 bytes uncompressed)");
        assert!(completed);
        assert_eq!(p.current_depot_percent, 0);
        assert_eq!(p.job_percent(), Some(50));

        // Second depot at 80% -> (1*100 + 80)/2 = 90.
        p.apply_line(" 80.00% depots/2379781/file");
        assert_eq!(p.job_percent(), Some(90));

        // Second depot done -> (2*100)/2 = 100.
        p.apply_line("Depot 2379781 - Downloaded 60189696 bytes (66662933 bytes uncompressed)");
        assert_eq!(p.completed_depots, 2);
        assert_eq!(p.job_percent(), Some(100));
    }

    #[test]
    fn progress_completed_never_exceeds_total() {
        let mut p = DownloadProgress::default();
        p.apply_line("Downloading depot 228984 manifest 111");
        // Two completion lines for the single known depot: completed is clamped.
        p.apply_line("Depot 228984 - Downloaded 1 bytes (1 bytes uncompressed)");
        p.apply_line("Depot 228984 - Downloaded 1 bytes (1 bytes uncompressed)");
        assert_eq!(p.completed_depots, 1);
        assert_eq!(p.job_percent(), Some(100));
    }

    #[test]
    fn progress_bytes_weight_depots_by_size() {
        // 50 MB depot followed by a 50 GB one: finishing the first must not jump
        // the whole job to 50%.
        let mut p = DownloadProgress::default();
        p.apply_line("Downloading depot 1 manifest");
        p.apply_line("Downloading depot 2 manifest");
        p.apply_line("[progress] 1 0/50000000 0/50050000000");
        assert_eq!((p.job_percent(), p.current_depot_percent), (Some(0), 0));

        p.apply_line("[progress] 1 50000000/50000000 50000000/50050000000");
        assert_eq!((p.job_percent(), p.current_depot_percent), (Some(0), 100));
        p.apply_line("Depot 1 - Downloaded 1 bytes (50000000 bytes uncompressed)");
        assert_eq!((p.job_percent(), p.current_depot_percent), (Some(0), 0));
        assert_eq!(p.completed_depots, 1);

        p.apply_line("[progress] 2 25000000000/50000000000 25050000000/50050000000");
        assert_eq!((p.job_percent(), p.current_depot_percent), (Some(50), 50));

        // The bar stays full after the last depot instead of dropping to 0.
        p.apply_line("[progress] 2 50000000000/50000000000 50050000000/50050000000");
        p.apply_line("Depot 2 - Downloaded 1 bytes (50000000000 bytes uncompressed)");
        assert_eq!((p.job_percent(), p.current_depot_percent), (Some(100), 100));

        p.reset();
        assert_eq!((p.job_percent(), p.current_depot_percent), (None, 0));
    }

    #[test]
    fn progress_rounds_down_and_handles_empty_depots() {
        let mut p = DownloadProgress::default();
        p.apply_line("Downloading depot 1 manifest");
        p.apply_line("[progress] 1 999/1000 999/1000");
        assert_eq!((p.job_percent(), p.current_depot_percent), (Some(99), 99));

        p.apply_line("[progress] 1 0/0 0/0");
        assert_eq!((p.job_percent(), p.current_depot_percent), (Some(100), 100));
    }

    #[test]
    fn progress_line_detection_ignores_other_output() {
        assert!(is_progress_line("[progress] 1 0/10 0/20"));
        assert_eq!(parse_progress_line("[progress] 1 3/10 4/20"), Some(((3, 10), (4, 20))));
        for line in [
            " 50.00% depots/1/[progress] 1 0/10 0/20",
            "Downloading depot 1",
            "[progress] 1 garbage",
        ] {
            assert_eq!(parse_progress_line(line), None, "{line}");
        }
    }

    #[test]
    fn verify_lines_give_a_percent() {
        assert!(is_progress_line("[verify] 0/10"));
        assert_eq!(parse_verify_line("[verify] 0/10"), Some(0));
        assert_eq!(parse_verify_line("[verify] 999/1000"), Some(99));
        assert_eq!(parse_verify_line("[verify] 10/10"), Some(100));
        // Only empty files: nothing to hash, so it's done right away.
        assert_eq!(parse_verify_line("[verify] 0/0"), Some(100));
        for line in ["[verify] garbage", "[progress] 1 3/10 4/20", "Verifying 5 files"] {
            assert_eq!(parse_verify_line(line), None, "{line}");
        }
    }

    #[test]
    fn verify_download_is_only_passed_when_enabled() {
        let has_flag = |job: &JobMetadata| {
            build_depot_args(job, None).unwrap().contains(&"-verify-download".to_string())
        };
        let mut job = base_job();
        assert!(!has_flag(&job));
        job.verify_download = true;
        assert!(has_flag(&job));
    }

    #[test]
    fn os_selection_maps_each_arch() {
        assert_eq!(map_os_selection("Windows x64"), ("windows", "64"));
        assert_eq!(map_os_selection("Windows x86"), ("windows", "32"));
        assert_eq!(map_os_selection("Linux x64"), ("linux", "64"));
        assert_eq!(map_os_selection("Linux x86"), ("linux", "32"));
        assert_eq!(map_os_selection("macOS x64"), ("macos", "64"));
    }

    #[test]
    fn os_selection_falls_back_to_windows_x64() {
        assert_eq!(map_os_selection("anything else"), ("windows", "64"));
    }

    // --- build_depot_args / redaction pinning tests ---
    //
    // These lock the exact DD argv shape and the log-redaction behavior so a
    // refactor can't silently change auth semantics or leak a password into
    // the emitted command-line log.

    use super::{build_depot_args, redact_7z_password_args, redact_dd_password_args, JobMetadata};

    fn base_job() -> JobMetadata {
        JobMetadata {
            app_id: "440".to_string(),
            os: "Windows x64".to_string(),
            branch: "public".to_string(),
            branch_password: String::new(),
            depot_ids: Vec::new(),
            manifest_ids: Vec::new(),
            build_id_override: String::new(),
            language: String::new(),
            username: String::new(),
            password: String::new(),
            qr_enabled: false,
            clear_token: false,
            skip_compression: false,
            compression_password_enabled: false,
            compression_password: String::new(),
            custom_compression_args: String::new(),
            split_volume_size: String::new(),
            compression_level: Default::default(),
            test_archive: false,
            create_checksum_file: false,
            verify_download: false,
            add_appid_file: false,
            uploader_name: String::new(),
            upload_date: String::new(),
            template_profiles: Vec::new(),
        }
    }

    #[test]
    fn depot_args_anonymous_download_has_no_auth_args() {
        let args = build_depot_args(&base_job(), None).unwrap();
        assert_eq!(
            args,
            vec![
                "-progress", "-app", "440", "-branch", "public", "-os", "windows", "-osarch", "64"
            ]
        );
    }

    #[test]
    fn depot_args_language_follows_os() {
        let mut job = base_job();
        job.language = "german".to_string();
        let args = build_depot_args(&job, None).unwrap();
        assert_eq!(
            args,
            vec![
                "-progress", "-app", "440", "-branch", "public", "-os", "windows", "-osarch", "64",
                "-language", "german"
            ]
        );
    }

    #[test]
    fn depot_args_username_password_shape() {
        let mut job = base_job();
        job.username = "user1".to_string();
        job.password = "hunter2".to_string();
        let args = build_depot_args(&job, Some("/cfg")).unwrap();
        assert_eq!(
            args,
            vec![
                "-progress",
                "-config-dir", "/cfg",
                "-app", "440",
                "-branch", "public",
                "-os", "windows",
                "-osarch", "64",
                "-username", "user1",
                "-password", "hunter2",
                "-remember-password",
            ]
        );
    }

    #[test]
    fn depot_args_qr_login_never_includes_credentials() {
        let mut job = base_job();
        job.qr_enabled = true;
        // Even if stale credentials are present, QR mode must not emit them.
        job.username = "user1".to_string();
        job.password = "hunter2".to_string();
        job.clear_token = true;
        let args = build_depot_args(&job, None).unwrap();
        assert!(args.contains(&"-qr".to_string()));
        assert!(args.contains(&"-remember-password".to_string()));
        assert!(args.contains(&"-clear-token".to_string()));
        assert!(!args.contains(&"-username".to_string()));
        assert!(!args.contains(&"-password".to_string()));
        assert!(!args.iter().any(|a| a == "hunter2"));
    }

    #[test]
    fn depot_args_branch_password_only_for_nonpublic_branch() {
        let mut job = base_job();
        job.branch_password = "beta-secret".to_string();
        // public branch: no -branchpassword even when one is set.
        let args = build_depot_args(&job, None).unwrap();
        assert!(!args.contains(&"-branchpassword".to_string()));

        job.branch = "beta".to_string();
        let args = build_depot_args(&job, None).unwrap();
        let idx = args.iter().position(|a| a == "-branchpassword").unwrap();
        assert_eq!(args[idx + 1], "beta-secret");
    }

    #[test]
    fn depot_args_unknown_appid_and_empty_config_dir_are_omitted() {
        let mut job = base_job();
        job.app_id = "unknown".to_string();
        let args = build_depot_args(&job, Some("")).unwrap();
        assert!(!args.contains(&"-app".to_string()));
        assert!(!args.contains(&"-config-dir".to_string()));
    }

    #[test]
    fn dd_redaction_masks_password_and_branchpassword_values() {
        let args: Vec<String> = [
            "-app", "440", "-password", "hunter2", "-branchpassword", "beta-secret",
            "-username", "user1",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let redacted = redact_dd_password_args(&args);
        assert!(!redacted.iter().any(|a| a == "hunter2"));
        assert!(!redacted.iter().any(|a| a == "beta-secret"));
        // Flags, structure, and non-secret values must be preserved.
        assert_eq!(
            redacted,
            vec![
                "-app", "440", "-password", "********", "-branchpassword", "********",
                "-username", "user1",
            ]
        );
    }

    #[test]
    fn dd_redaction_handles_trailing_flag_without_value() {
        let args: Vec<String> = ["-password"].iter().map(|s| s.to_string()).collect();
        assert_eq!(redact_dd_password_args(&args), vec!["-password"]);
    }

    #[test]
    fn sevenzip_redaction_masks_inline_password() {
        let args: Vec<String> = ["a", "-phunter2", "-v100m", "out.7z"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let redacted = redact_7z_password_args(&args);
        assert!(!redacted.iter().any(|a| a.contains("hunter2")));
        assert_eq!(redacted, vec!["a", "-p********", "-v100m", "out.7z"]);
    }
}
