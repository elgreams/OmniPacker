use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use crate::template_metadata::TemplateChecksum;

const READ_BUFFER_BYTES: usize = 1024 * 1024;

#[derive(Debug)]
pub enum HashError {
    Cancelled,
    Failed(String),
}

/// SHA-256 of every file, in the order given. `on_progress` receives the
/// percent of all bytes hashed so far, only when it changes. `is_cancelled` is
/// polled once per read, so a cancel takes effect mid-file.
pub fn hash_files(
    files: &[PathBuf],
    is_cancelled: impl Fn() -> bool,
    mut on_progress: impl FnMut(u8),
) -> Result<Vec<TemplateChecksum>, HashError> {
    let mut total_bytes = 0u64;
    for path in files {
        total_bytes += std::fs::metadata(path)
            .map_err(|e| HashError::Failed(format!("Failed to read {}: {e}", path.display())))?
            .len();
    }

    let mut buffer = vec![0u8; READ_BUFFER_BYTES];
    let mut hashed_bytes = 0u64;
    let mut last_percent = 0u8;
    let mut checksums = Vec::with_capacity(files.len());

    for path in files {
        let read_error =
            |e: std::io::Error| HashError::Failed(format!("Failed to read {}: {e}", path.display()));
        let mut file = File::open(path).map_err(read_error)?;
        let mut hasher = Sha256::new();
        loop {
            if is_cancelled() {
                return Err(HashError::Cancelled);
            }
            let read = file.read(&mut buffer).map_err(read_error)?;
            if read == 0 {
                break;
            }
            hasher.update(&buffer[..read]);
            hashed_bytes += read as u64;
            let percent = (hashed_bytes * 100 / total_bytes.max(1)).min(100) as u8;
            if percent != last_percent {
                last_percent = percent;
                on_progress(percent);
            }
        }
        checksums.push(TemplateChecksum {
            file_name: path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default(),
            sha256: format!("{:x}", hasher.finalize()),
        });
    }

    Ok(checksums)
}

/// `Game.7z` -> `Game.7z.sha256`. Split archives share one file for all volumes.
pub fn checksum_file_path(archive_path: &Path) -> PathBuf {
    let mut name = archive_path.as_os_str().to_os_string();
    name.push(".sha256");
    PathBuf::from(name)
}

/// Writes the standard `<hash>  <file name>` lines that `sha256sum -c` and
/// 7-Zip both read.
pub fn write_checksum_file(
    archive_path: &Path,
    checksums: &[TemplateChecksum],
) -> std::io::Result<PathBuf> {
    let path = checksum_file_path(archive_path);
    let contents: String = checksums
        .iter()
        .map(|c| format!("{}  {}\n", c.sha256, c.file_name))
        .collect();
    std::fs::write(&path, contents)?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    const ABC_SHA256: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    const EMPTY_SHA256: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

    fn temp_dir(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "omnipacker_checksum_{label}_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn hashes_match_known_values_and_keep_order() {
        let dir = temp_dir("known");
        let files = vec![dir.join("g.7z.001"), dir.join("g.7z.002")];
        std::fs::write(&files[0], b"abc").unwrap();
        std::fs::write(&files[1], b"").unwrap();

        let checksums = hash_files(&files, || false, |_| {}).unwrap();
        assert_eq!(checksums.len(), 2);
        assert_eq!(checksums[0].file_name, "g.7z.001");
        assert_eq!(checksums[0].sha256, ABC_SHA256);
        assert_eq!(checksums[1].file_name, "g.7z.002");
        assert_eq!(checksums[1].sha256, EMPTY_SHA256);

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn progress_spans_all_files_and_ends_at_100() {
        let dir = temp_dir("progress");
        let files = vec![dir.join("a"), dir.join("b")];
        for file in &files {
            std::fs::write(file, vec![7u8; READ_BUFFER_BYTES * 2]).unwrap();
        }

        let mut seen = Vec::new();
        hash_files(&files, || false, |p| seen.push(p)).unwrap();
        assert_eq!(seen.last(), Some(&100));
        assert!(seen.windows(2).all(|w| w[0] < w[1]), "not increasing: {seen:?}");
        // The first file is only half of the work.
        assert!(seen.contains(&50));

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn cancel_stops_in_the_middle_of_a_file() {
        let dir = temp_dir("cancel");
        let file = dir.join("a");
        std::fs::write(&file, vec![7u8; READ_BUFFER_BYTES * 4]).unwrap();

        let polls = Cell::new(0);
        let result = hash_files(
            &[file],
            || {
                polls.set(polls.get() + 1);
                polls.get() > 2
            },
            |_| {},
        );
        assert!(matches!(result, Err(HashError::Cancelled)));
        assert_eq!(polls.get(), 3);

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn missing_file_is_an_error() {
        let missing = std::env::temp_dir().join("omnipacker_no_such_archive.7z");
        assert!(matches!(
            hash_files(&[missing], || false, |_| {}),
            Err(HashError::Failed(_))
        ));
    }

    #[test]
    fn checksum_file_has_one_line_per_volume() {
        let dir = temp_dir("write");
        let archive = dir.join("Game.7z");
        let checksums = vec![
            TemplateChecksum { file_name: "Game.7z.001".to_string(), sha256: "aa".to_string() },
            TemplateChecksum { file_name: "Game.7z.002".to_string(), sha256: "bb".to_string() },
        ];

        let path = write_checksum_file(&archive, &checksums).unwrap();
        assert_eq!(path, dir.join("Game.7z.sha256"));
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            "aa  Game.7z.001\nbb  Game.7z.002\n"
        );

        std::fs::remove_dir_all(&dir).ok();
    }
}
