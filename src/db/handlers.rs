use std::{fs, io, path::Path, str::FromStr};
use dioxus_sdk::i18n::*;

pub fn get_localization() -> io::Result<Vec<Language>> {
    let mut file_contents_map = Vec::new();
    for entry in fs::read_dir("assets/localization")? {
        let entry = entry?;
        let path = entry.path();

        if path.is_file() {
            let contents = fs::read_to_string(&path)?;
            file_contents_map.push(Language::from_str(&contents).unwrap());
        }
    }
    Ok(file_contents_map)
}

pub fn get_default_path() -> Option<String> {
    let path = 
        if let Some(mut path) = home::home_dir() {
            path.push("Music");
            path.to_string_lossy().into_owned()
        } else {
            #[cfg(target_os = "windows")]
            {
                r"C:\Users\Public\Music".to_owned()
            }
            #[cfg(not(target_os = "windows"))]
            {
                "~/Music".to_owned()
            }
        };

    if Path::new(&path).exists() {
        return Some(path);
    }

    None
}


