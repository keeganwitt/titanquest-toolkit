use std::fs;
use std::path::{Component, Path, PathBuf};

pub(crate) struct SteamPaths {
    roots: Vec<PathBuf>,
    libraries: Vec<PathBuf>,
}

impl SteamPaths {
    pub(crate) fn discover() -> Self {
        Self::from_locations(dirs::home_dir().as_deref(), dirs::data_dir().as_deref())
    }

    pub(crate) fn from_locations(home: Option<&Path>, data: Option<&Path>) -> Self {
        let mut roots = Vec::new();
        if let Some(data) = data {
            push_existing_dir(&mut roots, &data.join("Steam"));
        }
        if let Some(home) = home {
            for relative in [
                ".local/share/Steam",
                ".steam/steam",
                ".steam/root",
                ".steam/debian-installation",
                ".var/app/com.valvesoftware.Steam/.local/share/Steam",
                ".var/app/com.valvesoftware.Steam/data/Steam",
            ] {
                push_existing_dir(&mut roots, &home.join(relative));
            }
        }

        let mut libraries = Vec::new();
        for root in &roots {
            push_existing_dir(&mut libraries, root);
            let vdf = root.join("steamapps/libraryfolders.vdf");
            if let Ok(text) = fs::read_to_string(vdf) {
                for library in values(&text, "path").map(PathBuf::from) {
                    if library.is_absolute() {
                        push_existing_dir(&mut libraries, &library);
                    }
                }
            }
        }
        Self { roots, libraries }
    }

    pub(crate) fn install_dirs(&self, app_id: &str, fallback: &str) -> Vec<PathBuf> {
        let mut installs = Vec::new();
        for library in &self.libraries {
            let steamapps = library.join("steamapps");
            let common = steamapps.join("common");
            let manifest = steamapps.join(format!("appmanifest_{app_id}.acf"));
            if let Ok(text) = fs::read_to_string(manifest)
                && let Some(folder) = values(&text, "installdir").next()
            {
                let folder = Path::new(&folder);
                let mut components = folder.components();
                if matches!(components.next(), Some(Component::Normal(_)))
                    && components.next().is_none()
                {
                    push_existing_dir(&mut installs, &common.join(folder));
                }
            }
            push_existing_dir(&mut installs, &common.join(fallback));
        }
        installs
    }

    pub(crate) fn proton_save_dirs(&self, app_id: &str, relative: &str) -> Vec<PathBuf> {
        let relative = Path::new(relative);
        let mut saves = Vec::new();
        for library in &self.libraries {
            let users = library
                .join("steamapps/compatdata")
                .join(app_id)
                .join("pfx/drive_c/users");
            let Ok(profiles) = fs::read_dir(users) else {
                continue;
            };
            let mut profiles: Vec<_> = profiles.flatten().map(|entry| entry.path()).collect();
            profiles.sort();
            for profile in profiles {
                push_existing_dir(&mut saves, &profile.join(relative));
                if let Ok(suffix) = relative.strip_prefix("Documents") {
                    push_existing_dir(&mut saves, &profile.join("My Documents").join(suffix));
                }
            }
        }
        saves
    }

    pub(crate) fn cloud_save_dirs(&self, app_id: &str, relative: &str) -> Vec<(String, PathBuf)> {
        let mut saves = Vec::new();
        for root in &self.roots {
            let Ok(accounts) = fs::read_dir(root.join("userdata")) else {
                continue;
            };
            let mut accounts: Vec<_> = accounts.flatten().collect();
            accounts.sort_by_key(|entry| entry.file_name());
            for account in accounts {
                let candidate = account.path().join(app_id).join("remote").join(relative);
                if let Ok(path) = candidate.canonicalize()
                    && path.is_dir()
                    && !saves.iter().any(|(_, existing)| existing == &path)
                {
                    saves.push((account.file_name().to_string_lossy().into_owned(), path));
                }
            }
        }
        saves
    }
}

fn values<'a>(text: &'a str, key: &'a str) -> impl Iterator<Item = String> + 'a {
    text.lines().filter_map(move |line| {
        let mut fields = line.trim_start().strip_prefix('"')?.splitn(4, '"');
        if !fields.next()?.eq_ignore_ascii_case(key) {
            return None;
        }
        fields.next()?;
        Some(fields.next()?.replace("\\\\", "\\"))
    })
}

fn push_existing_dir(paths: &mut Vec<PathBuf>, candidate: &Path) {
    if let Ok(path) = candidate.canonicalize()
        && path.is_dir()
        && !paths.contains(&path)
    {
        paths.push(path);
    }
}
