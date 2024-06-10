use std::path::PathBuf;
use tokio::fs;
use lofty::{file::TaggedFileExt, probe::Probe};
async fn get_music_metadata(dir_path: &str, excluded: Vec<&str>) -> Result<(), Box<dyn std::error::Error>> {
    let exclude: Vec<PathBuf> = excluded.into_iter().map(PathBuf::from).collect();

    let mut stack = vec![PathBuf::from(dir_path)];

    while let Some(dir) = stack.pop() {
        let mut entries = fs::read_dir(&dir).await?;

        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();

            if path.is_dir() && exclude.iter().any(|x| x == &path) {
                stack.push(path.clone());
            } else if path.is_file() {

                let file = Probe::open(&path)?;
                let tagged_file = match file.read() {
                    Ok(file) => file,
                    Err(_) => {
                        Probe::open(&path)?.guess_file_type()?.read()?
                    }
                };
                tagged_file
                

                   
                
                

            }
        }
    }

    Ok(())
}