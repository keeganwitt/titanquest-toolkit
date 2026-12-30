use std::fs;
use std::os::unix::fs::symlink;

use super::{linux_install_dir, linux_save_roots};
use crate::steam_linux::SteamPaths;

#[test]
fn discovers_steam_and_proton_paths_from_a_secondary_library() {
    let home = tempfile::tempdir().unwrap();
    let steam_root = home
        .path()
        .join(".var/app/com.valvesoftware.Steam/.local/share/Steam");
    let library = home.path().join("Secondary Library");
    fs::create_dir_all(steam_root.join("steamapps")).unwrap();
    fs::create_dir_all(library.join("steamapps")).unwrap();
    fs::create_dir_all(home.path().join(".steam")).unwrap();
    symlink(&steam_root, home.path().join(".steam/steam")).unwrap();
    fs::write(
        steam_root.join("steamapps/libraryfolders.vdf"),
        format!(
            "\"libraryfolders\"\n{{\n  \"1\"\n  {{\n    \"path\" \"{}\"\n  }}\n}}\n",
            library.display()
        ),
    )
    .unwrap();
    fs::write(
        library.join("steamapps/appmanifest_475150.acf"),
        "\"AppState\"\n{\n  \"installdir\" \"Custom Titan Quest\"\n}\n",
    )
    .unwrap();

    let install = library.join("steamapps/common/Custom Titan Quest");
    fs::create_dir_all(install.join("Database")).unwrap();
    fs::write(install.join("Database/database.arz"), []).unwrap();
    let local = library.join(
        "steamapps/compatdata/475150/pfx/drive_c/users/steamuser/Documents/My Games/Titan Quest - Immortal Throne/SaveData",
    );
    let cloud = steam_root.join("userdata/123/475150/remote/SaveData");
    for save in [&local, &cloud] {
        fs::create_dir_all(save.join("Main/_Fixture")).unwrap();
        fs::write(save.join("Main/_Fixture/Player.chr"), []).unwrap();
    }

    let steam = SteamPaths::from_locations(Some(home.path()), None);
    assert_eq!(linux_install_dir(&steam), Some(install));
    let roots = linux_save_roots(&steam);
    assert_eq!(roots.len(), 2);
    assert_eq!(roots[0].path, local);
    assert_eq!(roots[0].character_count, 1);
    assert_eq!(roots[1].path, cloud);
    assert_eq!(roots[1].character_count, 1);
}
