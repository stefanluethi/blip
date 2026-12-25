//! Writing files without losing the old ones.

/// Writes `bytes` to the file at `path`. A file there is replaced once all is written
/// beside it, so that it stays as it was if that fails, e.g. on a full disk.
pub(crate) fn write(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::{fs, io::Write as _};
    // the file a symlink points to, so that the symlink stays one
    let Ok(target) = path.canonicalize() else {
        return fs::write(path, bytes);
    };
    // a file that may not be written is not replaced either
    let old = fs::OpenOptions::new().write(true).open(&target);
    let permissions = old?.metadata()?.permissions();
    let beside = target.with_added_extension("saving");
    if let Ok(mut new) = fs::File::create(&beside) {
        new.set_permissions(permissions).ok();
        // a network drive may tell only when synced that it is full
        let written = new.write_all(bytes).and_then(|()| new.sync_all());
        if written.is_ok() && fs::rename(&beside, &target).is_ok() {
            return Ok(());
        }
        fs::remove_file(&beside).ok();
        written?;
    }
    // the folder takes no new file, or not in place of this one
    fs::write(target, bytes)
}

#[cfg(test)]
mod tests;
