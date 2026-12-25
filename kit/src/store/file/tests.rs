use super::*;

#[test]
#[cfg(target_os = "linux")]
fn a_save_that_fails_leaves_the_file_as_it_was() {
    // verifies REQ_FILE_SAVED
    use std::fs;
    use std::os::unix::fs::{PermissionsExt, symlink};

    let folder = std::env::temp_dir().join(format!("blip-save-{}", std::process::id()));
    fs::create_dir_all(&folder).unwrap();
    let file = folder.join("a.blip");
    let link = folder.join("link.blip");
    symlink(&file, &link).unwrap();
    let files = || fs::read_dir(&folder).unwrap().count();
    let mode = |path| fs::metadata(path).unwrap().permissions().mode() & 0o777;

    // a new file, here where a symlink points
    write(&link, b"first").unwrap();
    assert_eq!(fs::read(&file).unwrap(), b"first");

    // a full disk
    symlink("/dev/full", folder.join("a.blip.saving")).unwrap();
    assert!(write(&file, b"second").is_err());
    assert_eq!(fs::read(&file).unwrap(), b"first");
    assert_eq!(files(), 2);

    // written over: a symlink stays one, the file keeps its permissions
    fs::set_permissions(&file, fs::Permissions::from_mode(0o640)).unwrap();
    write(&link, b"third").unwrap();
    assert_eq!(fs::read(&file).unwrap(), b"third");
    assert!(link.is_symlink());
    assert_eq!(mode(&file), 0o640);
    assert_eq!(files(), 2);

    // a folder that takes no new file
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o555)).unwrap();
    let written = write(&file, b"fourth");
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).unwrap();
    written.unwrap();
    assert_eq!(fs::read(&file).unwrap(), b"fourth");

    // a file that may not be written is not replaced
    fs::set_permissions(&file, fs::Permissions::from_mode(0o440)).unwrap();
    assert!(write(&file, b"fifth").is_err());
    fs::remove_dir_all(&folder).unwrap();
}
