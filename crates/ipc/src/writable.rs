//! Writable-folder check: proves a destination folder can actually be created and written.

use std::path::Path;

/// Proves `dir` can be written: made when it isn't there, a small file written and removed.
/// Returns the step that failed ("can't be made", "takes no file") and the system's error.
pub fn try_write(dir: &Path) -> Result<(), (&'static str, std::io::Error)> {
    std::fs::create_dir_all(dir).map_err(|e| ("can't be made", e))?;
    let file = dir.join(format!(".tdm-write-check-{}", std::process::id()));
    std::fs::write(&file, b"TDM").map_err(|e| ("takes no file", e))?;
    let _ = std::fs::remove_file(&file);
    Ok(())
}
