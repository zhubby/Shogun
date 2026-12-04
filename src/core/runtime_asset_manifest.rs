//! A shared allowlist for staging and auditing portable runtime resources.
//! Authoring originals, previews and generation tools stay in the source tree.

use std::collections::BTreeSet;
use std::fs::{self, OpenOptions};
use std::io;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    version: u32,
    required_files: Vec<String>,
    optional_files: Vec<String>,
    image_directories: Vec<String>,
}

#[derive(Debug, Serialize)]
pub(super) struct RuntimeAssetReport {
    pub files: usize,
    pub bytes: u64,
    pub officer_portraits: usize,
    pub terrain_present: bool,
}

#[derive(Debug)]
struct AssetFile {
    relative: PathBuf,
    bytes: u64,
}

fn manifest() -> Result<Manifest, String> {
    serde_json::from_str(include_str!("../../packaging/runtime-assets.json"))
        .map_err(|error| format!("Cannot read runtime asset manifest: {error}"))
}

pub(super) fn verify(directory: &Path) -> Result<RuntimeAssetReport, String> {
    let (_, files) = collect_files(directory, &manifest()?)?;
    Ok(report(&files))
}

/// Creates a new assets directory. Existing output and source files are never
/// overwritten; a failed copy leaves its fresh staging directory for inspection.
pub(super) fn stage(source: &Path, destination: &Path) -> Result<RuntimeAssetReport, String> {
    stage_with_manifest(source, destination, &manifest()?)
}

fn stage_with_manifest(
    source: &Path,
    destination: &Path,
    manifest: &Manifest,
) -> Result<RuntimeAssetReport, String> {
    let (source, files) = collect_files(source, manifest)?;
    let name = destination
        .file_name()
        .ok_or("The asset destination must name a new directory")?;
    let parent = destination
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
        .canonicalize()
        .map_err(|error| format!("Cannot resolve asset destination parent: {error}"))?;
    let destination = parent.join(name);
    if destination.starts_with(&source) || source.starts_with(&destination) {
        return Err("Asset source and destination must not overlap".into());
    }
    fs::create_dir(&destination)
        .map_err(|error| format!("Cannot create new asset directory: {error}"))?;
    for file in &files {
        let target = destination.join(&file.relative);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("Cannot create asset subdirectory: {error}"))?;
        }
        let mut input = fs::File::open(source.join(&file.relative))
            .map_err(|error| format!("Cannot read asset {}: {error}", file.relative.display()))?;
        let mut output = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&target)
            .map_err(|error| format!("Cannot create asset {}: {error}", file.relative.display()))?;
        let copied = io::copy(&mut input, &mut output)
            .map_err(|error| format!("Cannot copy asset {}: {error}", file.relative.display()))?;
        if copied != file.bytes {
            return Err(format!(
                "Asset changed while staging: {}",
                file.relative.display()
            ));
        }
    }
    Ok(report(&files))
}

fn collect_files(
    directory: &Path,
    manifest: &Manifest,
) -> Result<(PathBuf, Vec<AssetFile>), String> {
    if manifest.version != 1 {
        return Err("Unsupported runtime asset manifest version".into());
    }
    let directory = directory
        .canonicalize()
        .map_err(|error| format!("Cannot resolve asset directory: {error}"))?;
    let mut files = Vec::new();
    let mut seen = BTreeSet::new();
    for (names, required) in [
        (&manifest.required_files, true),
        (&manifest.optional_files, false),
    ] {
        for name in names {
            let relative = relative_path(name)?;
            reserve_path(&mut seen, &relative)?;
            match asset_metadata(&directory, &relative)? {
                Some(metadata) => add_file(&mut files, relative, metadata)?,
                None if required => return Err(format!("Missing bundled asset: {name}")),
                None => {}
            }
        }
    }
    for name in &manifest.image_directories {
        let relative = relative_path(name)?;
        reserve_path(&mut seen, &relative)?;
        let Some(metadata) = asset_metadata(&directory, &relative)? else {
            continue;
        };
        if !metadata.is_dir() {
            return Err(format!("Asset image directory is not a directory: {name}"));
        }
        let entries = fs::read_dir(directory.join(&relative))
            .map_err(|error| format!("Cannot read asset directory {name}: {error}"))?;
        for entry in entries {
            let entry = entry.map_err(|error| format!("Cannot read image entry: {error}"))?;
            let image = relative.join(entry.file_name());
            if image.extension().is_none_or(|extension| extension != "png") {
                continue;
            }
            reserve_path(&mut seen, &image)?;
            let metadata = asset_metadata(&directory, &image)?
                .ok_or_else(|| format!("Asset disappeared: {}", image.display()))?;
            add_file(&mut files, image, metadata)?;
        }
    }
    files.sort_by(|first, second| first.relative.cmp(&second.relative));
    Ok((directory, files))
}

fn relative_path(name: &str) -> Result<PathBuf, String> {
    let path = Path::new(name);
    if name.is_empty()
        || name.contains(['\\', ':'])
        || path
            .components()
            .any(|part| !matches!(part, Component::Normal(_)))
    {
        return Err(format!("Invalid relative asset path: {name}"));
    }
    Ok(path.into())
}

fn reserve_path(seen: &mut BTreeSet<String>, path: &Path) -> Result<(), String> {
    if !seen.insert(path.to_string_lossy().to_ascii_lowercase()) {
        return Err(format!("Duplicate runtime asset path: {}", path.display()));
    }
    Ok(())
}

fn asset_metadata(root: &Path, relative: &Path) -> Result<Option<fs::Metadata>, String> {
    let mut current = root.to_path_buf();
    for component in relative.components() {
        current.push(component);
        match fs::symlink_metadata(&current) {
            Ok(metadata) if metadata.file_type().is_symlink() => {
                return Err(format!(
                    "Asset links are not supported: {}",
                    relative.display()
                ));
            }
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => {
                return Err(format!(
                    "Cannot inspect asset {}: {error}",
                    relative.display()
                ));
            }
        }
    }
    fs::metadata(&current)
        .map(Some)
        .map_err(|error| format!("Cannot read asset metadata {}: {error}", relative.display()))
}

fn add_file(
    files: &mut Vec<AssetFile>,
    relative: PathBuf,
    metadata: fs::Metadata,
) -> Result<(), String> {
    if !metadata.is_file() || metadata.len() == 0 {
        return Err(format!(
            "Bundled asset is empty or not a file: {}",
            relative.display()
        ));
    }
    files.push(AssetFile {
        relative,
        bytes: metadata.len(),
    });
    Ok(())
}

fn report(files: &[AssetFile]) -> RuntimeAssetReport {
    RuntimeAssetReport {
        files: files.len(),
        bytes: files.iter().map(|file| file.bytes).sum(),
        officer_portraits: files
            .iter()
            .filter(|file| file.relative.parent() == Some(Path::new("portraits/officers")))
            .count(),
        terrain_present: files
            .iter()
            .any(|file| file.relative == Path::new("maps/terrain/national-runtime.png")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_manifest() -> Manifest {
        Manifest {
            version: 1,
            required_files: vec!["required.txt".into()],
            optional_files: vec!["optional.txt".into()],
            image_directories: vec!["portraits/officers".into()],
        }
    }

    #[test]
    fn selection_keeps_runtime_portraits_and_excludes_authoring_files() {
        let temporary = tempfile::tempdir().unwrap();
        for (name, content) in [
            ("required.txt", "required"),
            ("optional.txt", "notice"),
            ("portraits/officers/liu_bei.png", "portrait"),
            ("portraits/officers/helper.js", "tool"),
            ("portraits/originals/liu_bei.png", "original"),
            ("maps/terrain/national-master.png", "master"),
        ] {
            let path = temporary.path().join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, content).unwrap();
        }
        let (_, files) = collect_files(temporary.path(), &test_manifest()).unwrap();
        assert_eq!(files.len(), 3);
        assert_eq!(report(&files).officer_portraits, 1);
        assert_eq!(report(&files).bytes, 22);
        assert_eq!(
            fs::read_to_string(temporary.path().join("portraits/originals/liu_bei.png")).unwrap(),
            "original"
        );
    }

    #[test]
    fn required_assets_fail_when_missing_empty_or_a_directory() {
        let temporary = tempfile::tempdir().unwrap();
        assert!(
            collect_files(temporary.path(), &test_manifest())
                .unwrap_err()
                .contains("Missing bundled asset")
        );
        fs::write(temporary.path().join("required.txt"), []).unwrap();
        assert!(
            collect_files(temporary.path(), &test_manifest())
                .unwrap_err()
                .contains("empty or not a file")
        );
        fs::remove_file(temporary.path().join("required.txt")).unwrap();
        fs::create_dir(temporary.path().join("required.txt")).unwrap();
        assert!(
            collect_files(temporary.path(), &test_manifest())
                .unwrap_err()
                .contains("empty or not a file")
        );
    }

    #[test]
    fn absent_optional_art_remains_supported() {
        let temporary = tempfile::tempdir().unwrap();
        fs::write(temporary.path().join("required.txt"), "required").unwrap();
        let (_, files) = collect_files(temporary.path(), &test_manifest()).unwrap();
        assert_eq!(files.len(), 1);
        assert_eq!(report(&files).officer_portraits, 0);
        assert!(!report(&files).terrain_present);
    }

    #[test]
    fn manifest_rejects_escape_paths_duplicates_and_unknown_versions() {
        let temporary = tempfile::tempdir().unwrap();
        for name in [
            "../outside",
            "/absolute",
            "C:/outside",
            "folder\\file",
            ".",
            "",
        ] {
            let mut manifest = test_manifest();
            manifest.required_files = vec![name.into()];
            assert!(
                collect_files(temporary.path(), &manifest)
                    .unwrap_err()
                    .contains("Invalid relative asset path"),
                "{name}"
            );
        }
        let mut manifest = test_manifest();
        manifest.required_files.clear();
        manifest.optional_files = vec!["same.png".into(), "SAME.png".into()];
        assert!(
            collect_files(temporary.path(), &manifest)
                .unwrap_err()
                .contains("Duplicate")
        );
        manifest.version = 2;
        assert!(
            collect_files(temporary.path(), &manifest)
                .unwrap_err()
                .contains("Unsupported")
        );
    }

    #[test]
    fn staging_copies_selected_bytes_once_without_altering_the_source() {
        let temporary = tempfile::tempdir().unwrap();
        let source = temporary.path().join("source");
        fs::create_dir(&source).unwrap();
        fs::write(source.join("required.txt"), "unchanged bytes").unwrap();
        fs::write(source.join("authoring.txt"), "keep source").unwrap();
        let destination = temporary.path().join("portable assets");
        let result = stage_with_manifest(&source, &destination, &test_manifest()).unwrap();
        assert_eq!(result.files, 1);
        assert_eq!(result.bytes, 15);
        assert_eq!(
            fs::read(destination.join("required.txt")).unwrap(),
            b"unchanged bytes"
        );
        assert!(!destination.join("authoring.txt").exists());
        assert_eq!(
            fs::read(source.join("authoring.txt")).unwrap(),
            b"keep source"
        );
        fs::write(destination.join("required.txt"), "player edit").unwrap();
        assert!(stage_with_manifest(&source, &destination, &test_manifest()).is_err());
        assert_eq!(
            fs::read(destination.join("required.txt")).unwrap(),
            b"player edit"
        );
        assert_eq!(
            fs::read(source.join("required.txt")).unwrap(),
            b"unchanged bytes"
        );
    }

    #[test]
    fn staging_rejects_missing_assets_and_overlapping_paths_before_creating_output() {
        let temporary = tempfile::tempdir().unwrap();
        let source = temporary.path().join("source");
        fs::create_dir(&source).unwrap();
        let destination = temporary.path().join("output");
        assert!(stage_with_manifest(&source, &destination, &test_manifest()).is_err());
        assert!(!destination.exists());
        fs::write(source.join("required.txt"), "required").unwrap();
        assert!(
            stage_with_manifest(&source, &source.join("output"), &test_manifest())
                .unwrap_err()
                .contains("must not overlap")
        );
        assert!(!source.join("output").exists());
        assert!(
            stage_with_manifest(&source, temporary.path(), &test_manifest())
                .unwrap_err()
                .contains("must not overlap")
        );
    }

    #[cfg(unix)]
    #[test]
    fn asset_selection_rejects_links_to_files_and_parent_directories() {
        use std::os::unix::fs::symlink;
        let temporary = tempfile::tempdir().unwrap();
        let source = temporary.path().join("source");
        fs::create_dir(&source).unwrap();
        fs::write(temporary.path().join("outside.txt"), "outside").unwrap();
        symlink(
            temporary.path().join("outside.txt"),
            source.join("required.txt"),
        )
        .unwrap();
        assert!(
            collect_files(&source, &test_manifest())
                .unwrap_err()
                .contains("links are not supported")
        );
        fs::remove_file(source.join("required.txt")).unwrap();
        fs::write(source.join("required.txt"), "required").unwrap();
        symlink(temporary.path(), source.join("portraits")).unwrap();
        assert!(
            collect_files(&source, &test_manifest())
                .unwrap_err()
                .contains("links are not supported")
        );
    }
}
