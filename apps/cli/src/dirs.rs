use std::path::PathBuf;

const DB_FILE_NAME: &str = "codex-tracker.sqlite";

#[derive(Debug, Clone)]
pub struct DataDirResolution {
    pub dir: PathBuf,
    pub matched_existing: bool,
}

pub fn resolve_data_dir() -> Result<DataDirResolution, String> {
    if let Ok(dir) = std::env::var("CODEX_TRACKER_DATA_DIR") {
        let dir = PathBuf::from(dir);
        return Ok(DataDirResolution {
            matched_existing: dir.join(DB_FILE_NAME).exists(),
            dir,
        });
    }

    if cfg!(target_os = "linux") {
        let dir = if let Ok(xdg_data_home) = std::env::var("XDG_DATA_HOME") {
            PathBuf::from(xdg_data_home).join("codex-tracker")
        } else if let Ok(home) = std::env::var("HOME") {
            PathBuf::from(home)
                .join(".local")
                .join("share")
                .join("codex-tracker")
        } else {
            PathBuf::from("codex-tracker-data")
        };

        return Ok(DataDirResolution {
            matched_existing: dir.join(DB_FILE_NAME).exists(),
            dir,
        });
    }

    if cfg!(target_os = "macos") {
        let home = std::env::var("HOME").map_err(|err| format!("resolve HOME: {}", err))?;
        let base = PathBuf::from(home)
            .join("Library")
            .join("Application Support");

        let candidates = [
            base.join("Codex Tracker"),
            base.join("com.codex.tracker"),
            base.join("codex-tracker"),
        ];

        for candidate in candidates.iter() {
            if candidate.join(DB_FILE_NAME).exists() {
                return Ok(DataDirResolution {
                    dir: candidate.clone(),
                    matched_existing: true,
                });
            }
        }

        return Ok(DataDirResolution {
            dir: base.join("codex-tracker"),
            matched_existing: false,
        });
    }

    Err("Unsupported OS for data directory resolution".to_string())
}
