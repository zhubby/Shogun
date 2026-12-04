use super::history_db::{HistoricalCatalog, SqliteHistoricalCatalog};
use super::ids::FactionId;
use super::model::*;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const AUTOSAVE_SLOT_ID: &str = "autosave";
const AUTOSAVE_DISPLAY_NAME: &str = "自动存档";

#[derive(Clone, Debug)]
pub struct SaveManager {
    base_dir: PathBuf,
}

#[derive(Clone, Debug, Default)]
pub struct SaveDirectory {
    pub entries: Vec<SaveSlotEntry>,
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct SaveSlotEntry {
    pub slot_id: String,
    pub meta: Option<SaveSlotMeta>,
    pub backup_meta: Option<SaveSlotMeta>,
    pub primary_issue: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveSource {
    Primary,
    Backup,
}

#[derive(Debug)]
pub struct LoadedSave {
    pub state: GameState,
    pub meta: SaveSlotMeta,
    pub source: SaveSource,
    pub recovery_reason: Option<String>,
}

#[derive(Debug)]
pub struct SavedSlot {
    pub meta: SaveSlotMeta,
    pub directory_warning: Option<String>,
}

impl SaveManager {
    pub fn new(base_dir: impl Into<PathBuf>) -> Self {
        Self {
            base_dir: base_dir.into(),
        }
    }

    pub fn default_dir() -> PathBuf {
        let directory = format!("saves-v{SAVE_VERSION}");
        if let Some(path) = super::profile_data_dir() {
            return path.join(directory);
        }
        ProjectDirs::from("", "", "Shogun")
            .map(|dirs| dirs.data_local_dir().join(&directory))
            .unwrap_or_else(|| PathBuf::from(".shogun").join(directory))
    }

    pub fn with_default_dir() -> Self {
        Self::new(Self::default_dir())
    }

    pub fn base_dir(&self) -> &Path {
        &self.base_dir
    }

    pub fn list_slots(&self) -> Result<Vec<SaveSlotMeta>, SaveError> {
        Ok(self
            .list_entries()?
            .entries
            .into_iter()
            .filter_map(|entry| entry.meta)
            .collect())
    }

    /// The manifest is an index, not the authority for whether a save exists.
    /// Discover primary and backup files even after an interrupted index update.
    pub fn list_entries(&self) -> Result<SaveDirectory, SaveError> {
        let mut directory = SaveDirectory::default();
        let mut candidates = BTreeMap::new();
        match self.read_manifest() {
            Ok(manifest) => {
                for meta in manifest.slots {
                    if validate_slot_id(&meta.slot_id).is_ok() {
                        candidates.insert(meta.slot_id.clone(), Some(meta));
                    }
                }
            }
            Err(error) => directory.warnings.push(error.to_string()),
        }
        match fs::read_dir(self.slots_dir()) {
            Ok(files) => {
                for file in files {
                    let file = file.map_err(SaveError::Io)?;
                    if !file.file_type().map_err(SaveError::Io)?.is_file() {
                        continue;
                    }
                    let name = file.file_name();
                    let Some(name) = name.to_str() else {
                        continue;
                    };
                    let Some(slot_id) = name
                        .strip_suffix(".json.bak")
                        .or_else(|| name.strip_suffix(".json"))
                    else {
                        continue;
                    };
                    if validate_slot_id(slot_id).is_ok() {
                        candidates.entry(slot_id.to_string()).or_insert(None);
                    }
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(SaveError::Io(error)),
        }
        for (slot_id, fallback) in candidates {
            let path = self.slot_path(&slot_id);
            if path.try_exists().map_err(SaveError::Io)?
                || backup_path(&path).try_exists().map_err(SaveError::Io)?
            {
                directory
                    .entries
                    .push(self.inspect_entry(&path, &slot_id, fallback));
            }
        }
        directory.entries.sort_by(|a, b| {
            b.meta
                .as_ref()
                .map_or(0, |meta| meta.saved_at_unix)
                .cmp(&a.meta.as_ref().map_or(0, |meta| meta.saved_at_unix))
                .then_with(|| a.slot_id.cmp(&b.slot_id))
        });
        Ok(directory)
    }

    pub fn save_slot(
        &self,
        slot_id: &str,
        display_name: &str,
        state: &GameState,
    ) -> Result<SaveSlotMeta, SaveError> {
        self.save_slot_with_report(slot_id, display_name, state)
            .map(|saved| saved.meta)
    }

    pub fn save_slot_with_report(
        &self,
        slot_id: &str,
        display_name: &str,
        state: &GameState,
    ) -> Result<SavedSlot, SaveError> {
        validate_slot_id(slot_id)?;
        fs::create_dir_all(self.slots_dir()).map_err(SaveError::Io)?;
        let meta = save_meta(slot_id, display_name, state);
        self.write_save_file(&self.slot_path(slot_id), meta.clone(), state)?;
        // A committed snapshot remains usable even if its derived index cannot
        // be updated. Return a warning, rather than claiming the save failed.
        let directory_warning = self.rebuild_manifest().err().map(|error| error.to_string());
        Ok(SavedSlot {
            meta,
            directory_warning,
        })
    }

    pub fn load_slot(&self, slot_id: &str) -> Result<GameState, SaveError> {
        validate_slot_id(slot_id)?;
        self.load_slot_with_recovery(slot_id)
            .map(|loaded| loaded.state)
    }

    pub fn load_slot_with_recovery(&self, slot_id: &str) -> Result<LoadedSave, SaveError> {
        validate_slot_id(slot_id)?;
        self.load_save_file(&self.slot_path(slot_id), slot_id, false)
    }

    pub fn load_slot_backup(&self, slot_id: &str) -> Result<LoadedSave, SaveError> {
        validate_slot_id(slot_id)?;
        self.load_save_file(&self.slot_path(slot_id), slot_id, true)
    }

    pub fn delete_slot(&self, slot_id: &str) -> Result<(), SaveError> {
        validate_slot_id(slot_id)?;
        remove_if_present(&self.slot_path(slot_id))?;
        remove_if_present(&backup_path(&self.slot_path(slot_id)))?;
        self.rebuild_manifest()
    }

    pub fn save_autosave(&self, state: &GameState) -> Result<SaveSlotMeta, SaveError> {
        fs::create_dir_all(self.autosave_dir()).map_err(SaveError::Io)?;
        let meta = save_meta(AUTOSAVE_SLOT_ID, AUTOSAVE_DISPLAY_NAME, state);
        self.write_save_file(&self.autosave_path(), meta.clone(), state)?;
        Ok(meta)
    }

    pub fn load_autosave(&self) -> Result<GameState, SaveError> {
        self.load_autosave_with_recovery()
            .map(|loaded| loaded.state)
    }

    pub fn load_autosave_with_recovery(&self) -> Result<LoadedSave, SaveError> {
        self.load_save_file(&self.autosave_path(), AUTOSAVE_SLOT_ID, false)
    }

    pub fn load_autosave_backup(&self) -> Result<LoadedSave, SaveError> {
        self.load_save_file(&self.autosave_path(), AUTOSAVE_SLOT_ID, true)
    }

    pub fn autosave_entry(&self) -> Result<Option<SaveSlotEntry>, SaveError> {
        let path = self.autosave_path();
        if !path.try_exists().map_err(SaveError::Io)?
            && !backup_path(&path).try_exists().map_err(SaveError::Io)?
        {
            return Ok(None);
        }
        Ok(Some(self.inspect_entry(&path, AUTOSAVE_SLOT_ID, None)))
    }

    pub fn autosave_meta(&self) -> Result<Option<SaveSlotMeta>, SaveError> {
        let path = self.autosave_path();
        let backup = backup_path(&path);
        if !path.try_exists().map_err(SaveError::Io)?
            && !backup.try_exists().map_err(SaveError::Io)?
        {
            return Ok(None);
        }
        match read_meta(&path, AUTOSAVE_SLOT_ID) {
            Ok(meta) => Ok(Some(meta)),
            Err(error @ SaveError::Version { .. }) => Err(error),
            Err(error) => read_meta(&backup, AUTOSAVE_SLOT_ID)
                .map(Some)
                .map_err(|backup_error| recovery_unavailable(&error, &backup_error)),
        }
    }

    pub fn delete_autosave(&self) -> Result<(), SaveError> {
        remove_if_present(&self.autosave_path())?;
        remove_if_present(&backup_path(&self.autosave_path()))
    }

    fn inspect_entry(
        &self,
        path: &Path,
        slot_id: &str,
        fallback: Option<SaveSlotMeta>,
    ) -> SaveSlotEntry {
        let primary = read_meta(path, slot_id);
        let backup = read_meta(&backup_path(path), slot_id);
        let backup_meta = backup.as_ref().ok().cloned();
        let (meta, primary_issue) = match (primary, backup) {
            (Ok(meta), _) => (Some(meta), None),
            (Err(error @ SaveError::Version { .. }), _) => (None, Some(error.to_string())),
            (Err(error), Err(backup_error @ SaveError::Version { .. })) => (
                None,
                Some(recovery_unavailable(&error, &backup_error).to_string()),
            ),
            (Err(error), _) => (
                fallback.or_else(|| backup_meta.clone()),
                Some(error.to_string()),
            ),
        };
        SaveSlotEntry {
            slot_id: slot_id.to_string(),
            meta,
            backup_meta,
            primary_issue,
        }
    }

    fn rebuild_manifest(&self) -> Result<(), SaveError> {
        let slots = self.list_slots()?;
        self.write_manifest(&SaveSlotManifest { slots })
    }

    fn read_manifest(&self) -> Result<SaveSlotManifest, SaveError> {
        let path = self.manifest_path();
        let body = match fs::read_to_string(path) {
            Ok(body) => body,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(SaveSlotManifest::default());
            }
            Err(error) => return Err(SaveError::Io(error)),
        };
        serde_json::from_str(&body).map_err(SaveError::Json)
    }

    fn write_manifest(&self, manifest: &SaveSlotManifest) -> Result<(), SaveError> {
        fs::create_dir_all(&self.base_dir).map_err(SaveError::Io)?;
        let body = serde_json::to_string_pretty(manifest).map_err(SaveError::Json)?;
        atomic_write(&self.manifest_path(), body.as_bytes())
    }

    fn write_save_file(
        &self,
        path: &Path,
        meta: SaveSlotMeta,
        state: &GameState,
    ) -> Result<(), SaveError> {
        let envelope = SaveEnvelope {
            version: SAVE_VERSION,
            meta,
            state: state.clone(),
        };
        validate_envelope(&envelope, &envelope.meta.slot_id)?;
        let body = serde_json::to_string_pretty(&envelope).map_err(SaveError::Json)?;
        let staged = StagedWrite::new(path, body.as_bytes())?;
        if path.try_exists().map_err(SaveError::Io)? {
            // Never rotate damaged bytes over the last valid backup. Unknown
            // versions must be opened with their matching game build.
            match read_envelope(path, &envelope.meta.slot_id) {
                Ok(_) => {
                    let previous = fs::read(path).map_err(SaveError::Io)?;
                    atomic_write(&backup_path(path), &previous)?;
                }
                Err(error @ SaveError::Version { .. }) => return Err(error),
                Err(SaveError::Io(error)) => return Err(SaveError::Io(error)),
                Err(_) => {}
            }
        }
        staged.commit(path)
    }

    fn load_save_file(
        &self,
        path: &Path,
        slot_id: &str,
        backup_only: bool,
    ) -> Result<LoadedSave, SaveError> {
        let (envelope, source, recovery_reason) = if backup_only {
            (
                read_envelope(&backup_path(path), slot_id)?,
                SaveSource::Backup,
                None,
            )
        } else {
            match read_envelope(path, slot_id) {
                Ok(envelope) => (envelope, SaveSource::Primary, None),
                // Do not silently roll a campaign back just because its latest
                // snapshot was made by a different version.
                Err(error @ SaveError::Version { .. }) => return Err(error),
                Err(error) => match read_envelope(&backup_path(path), slot_id) {
                    Ok(envelope) => (envelope, SaveSource::Backup, Some(error.to_string())),
                    Err(backup_error) => {
                        return Err(recovery_unavailable(&error, &backup_error));
                    }
                },
            }
        };
        let mut state = envelope.state;
        hydrate_technology_catalog(&mut state);
        Ok(LoadedSave {
            state,
            meta: envelope.meta,
            source,
            recovery_reason,
        })
    }

    fn manifest_path(&self) -> PathBuf {
        self.base_dir.join("manifest.json")
    }

    fn slots_dir(&self) -> PathBuf {
        self.base_dir.join("slots")
    }

    fn slot_path(&self, slot_id: &str) -> PathBuf {
        self.slots_dir().join(format!("{slot_id}.json"))
    }

    fn autosave_dir(&self) -> PathBuf {
        self.base_dir.join("autosave")
    }

    fn autosave_path(&self) -> PathBuf {
        self.autosave_dir().join("latest.json")
    }
}

fn backup_path(path: &Path) -> PathBuf {
    path.with_extension("json.bak")
}

#[derive(Deserialize)]
struct SaveHeader {
    meta: SaveSlotMeta,
}

#[derive(Deserialize)]
struct SaveFormatVersion {
    version: u32,
}

fn read_meta(path: &Path, slot_id: &str) -> Result<SaveSlotMeta, SaveError> {
    let body = fs::read(path).map_err(SaveError::Io)?;
    validate_format_version(&body)?;
    let header: SaveHeader = serde_json::from_slice(&body).map_err(SaveError::Json)?;
    validate_meta(&header.meta, slot_id)?;
    Ok(header.meta)
}

fn read_envelope(path: &Path, slot_id: &str) -> Result<SaveEnvelope, SaveError> {
    let body = fs::read(path).map_err(SaveError::Io)?;
    validate_format_version(&body)?;
    let envelope: SaveEnvelope = serde_json::from_slice(&body).map_err(SaveError::Json)?;
    validate_envelope(&envelope, slot_id)?;
    Ok(envelope)
}

fn validate_format_version(body: &[u8]) -> Result<(), SaveError> {
    let header: SaveFormatVersion = serde_json::from_slice(body).map_err(SaveError::Json)?;
    validate_version(header.version)
}

fn validate_version(found: u32) -> Result<(), SaveError> {
    if found != SAVE_VERSION {
        return Err(SaveError::Version {
            expected: SAVE_VERSION,
            found,
        });
    }
    Ok(())
}

fn recovery_unavailable(primary: &SaveError, backup: &SaveError) -> SaveError {
    SaveError::RecoveryUnavailable {
        primary: primary.to_string(),
        backup: backup.to_string(),
    }
}

fn save_io_error_message(error: &std::io::Error) -> &'static str {
    use std::io::ErrorKind;

    match error.kind() {
        ErrorKind::NotFound => "找不到存档文件或目录",
        ErrorKind::PermissionDenied => "无法访问存档文件，请检查读写权限",
        ErrorKind::StorageFull => "存档所在磁盘空间不足",
        _ => "存档文件操作失败",
    }
}

fn validate_meta(meta: &SaveSlotMeta, slot_id: &str) -> Result<(), SaveError> {
    if meta.slot_id != slot_id || !(1..=12).contains(&meta.month) {
        return Err(SaveError::InvalidData("存档的槽位或日期信息不一致".into()));
    }
    Ok(())
}

fn validate_envelope(envelope: &SaveEnvelope, slot_id: &str) -> Result<(), SaveError> {
    validate_version(envelope.version)?;
    validate_version(envelope.state.version)?;
    validate_meta(&envelope.meta, slot_id)?;
    let meta = &envelope.meta;
    let state = &envelope.state;
    if meta.turn != state.turn
        || meta.year != state.year
        || meta.month != state.month
        || meta.scenario_id != state.scenario_id
        || meta.player_faction_id != state.player_faction_id
        || !state.factions.contains_key(&state.player_faction_id)
    {
        return Err(SaveError::InvalidData("存档状态与槽位信息不一致".into()));
    }
    if state
        .cities
        .values()
        .any(|city| !city.position.x.is_finite() || !city.position.y.is_finite())
    {
        return Err(SaveError::InvalidData(
            "城池位置无效，未覆盖已有存档".into(),
        ));
    }
    Ok(())
}

fn remove_if_present(path: &Path) -> Result<(), SaveError> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(SaveError::Io(error)),
    }
}

/// Same-directory staging and rename avoid truncating the current snapshot.
/// A valid previous snapshot is separately flushed before primary replacement.
struct StagedWrite {
    path: PathBuf,
}

impl StagedWrite {
    fn new(destination: &Path, body: &[u8]) -> Result<Self, SaveError> {
        static SEQUENCE: AtomicU64 = AtomicU64::new(0);
        let parent = destination
            .parent()
            .ok_or_else(|| SaveError::InvalidData("存档目录不存在".into()))?;
        for _ in 0..32 {
            let sequence = SEQUENCE.fetch_add(1, Ordering::Relaxed);
            let path = parent.join(format!(".save-{}-{sequence}.tmp", std::process::id()));
            let file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path);
            match file {
                Ok(mut file) => {
                    let staged = Self { path };
                    let written = file.write_all(body).and_then(|()| file.sync_all());
                    drop(file);
                    written.map_err(SaveError::Io)?;
                    return Ok(staged);
                }
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(SaveError::Io(error)),
            }
        }
        Err(SaveError::InvalidData(
            "无法创建存档临时文件，请稍后重试".into(),
        ))
    }

    fn commit(self, destination: &Path) -> Result<(), SaveError> {
        fs::rename(&self.path, destination).map_err(SaveError::Io)
    }
}

impl Drop for StagedWrite {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

fn atomic_write(path: &Path, body: &[u8]) -> Result<(), SaveError> {
    StagedWrite::new(path, body)?.commit(path)
}

fn save_meta(slot_id: &str, display_name: &str, state: &GameState) -> SaveSlotMeta {
    SaveSlotMeta {
        slot_id: slot_id.to_string(),
        display_name: display_name.to_string(),
        scenario_id: state.scenario_id.clone(),
        scenario_name: state.scenario_name.clone(),
        scenario_era_name: state.scenario_era_name.clone(),
        player_faction_id: state.player_faction_id.clone(),
        turn: state.turn,
        year: state.year,
        month: state.month,
        saved_at_unix: now_unix(),
    }
}

fn hydrate_technology_catalog(state: &mut GameState) {
    if !state.technology_catalog.is_empty() {
        return;
    }
    let Ok(catalog) = saved_metadata_catalog(SqliteHistoricalCatalog::default_path()) else {
        return;
    };
    if let Ok(technology_catalog) = catalog.technology_catalog() {
        state.technology_catalog = technology_catalog;
    }
}

fn saved_metadata_catalog(
    path: impl AsRef<Path>,
) -> Result<SqliteHistoricalCatalog, super::history_db::HistoryDbError> {
    // Loading a save must not migrate user data. The bundled SQLite catalog can
    // restore static rules even when the local catalog is absent or unavailable.
    SqliteHistoricalCatalog::open(path).or_else(|_| SqliteHistoricalCatalog::in_memory_from_seed())
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct SaveSlotManifest {
    pub slots: Vec<SaveSlotMeta>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SaveSlotMeta {
    pub slot_id: String,
    pub display_name: String,
    pub scenario_id: String,
    pub scenario_name: String,
    pub scenario_era_name: String,
    pub player_faction_id: FactionId,
    pub turn: u32,
    pub year: i32,
    pub month: u8,
    pub saved_at_unix: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
struct SaveEnvelope {
    version: u32,
    meta: SaveSlotMeta,
    state: GameState,
}

#[derive(Debug, thiserror::Error)]
pub enum SaveError {
    #[error("{}", save_io_error_message(.0))]
    Io(#[from] std::io::Error),
    #[error("存档内容不完整或格式损坏")]
    Json(#[from] serde_json::Error),
    #[error("{0}")]
    InvalidData(String),
    #[error("无法读取存档：{primary}；备份也不可用：{backup}。文件已保留")]
    RecoveryUnavailable { primary: String, backup: String },
    #[error("无效的存档槽位（{0}）")]
    InvalidSlotId(String),
    #[error("存档版本不符。本版需要版本 {expected}，该文件为版本 {found}")]
    Version { expected: u32, found: u32 },
}

fn validate_slot_id(slot_id: &str) -> Result<(), SaveError> {
    let valid = !slot_id.is_empty()
        && slot_id
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_');
    if valid {
        Ok(())
    } else {
        Err(SaveError::InvalidSlotId(slot_id.to_string()))
    }
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_external_catalog_restores_static_rules_without_creating_user_database() {
        let temp = tempfile::tempdir().unwrap();
        let missing = temp.path().join("missing.sqlite");
        let catalog = saved_metadata_catalog(&missing).unwrap();
        assert_eq!(catalog.technology_catalog().unwrap().len(), 28);
        assert!(!missing.exists());
    }
}
