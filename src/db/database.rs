use once_cell::sync::Lazy;
use tracing::warn;
use std::{borrow::Cow, path::PathBuf, result};

use surrealdb::{
    engine::local::Db, 
    sql::{Number, Thing},
    Error, Surreal
};
#[cfg(not(debug_assertions))]
use surrealdb::engine::local::SurrealKV;

#[cfg(debug_assertions)]
use surrealdb::engine::local::Mem;

use super::models::{Album, Artist, Record, Size, Storage, Track};

static DB: Lazy<Surreal<Db>> = Lazy::new(Surreal::init);

pub async fn init() -> Result<(), Error> {
    #[cfg(not(debug_assertions))]
    DB.connect::<SurrealKV>(get_default_path()).await?;
    #[cfg(debug_assertions)]
    DB.connect::<Mem>(()).await?;

    DB.use_ns("local").use_db("music").await?;
    Ok(())
}

pub async fn export() {
    let mut db_path = std::env::current_exe().unwrap();
    db_path.pop();
    db_path.push("export.sql");
    let _ = DB.export(db_path).await;
}

pub fn get_default_path() -> PathBuf {
    let mut db_path = std::env::current_exe().unwrap();
    db_path.pop();
    db_path.push("db");
    db_path
}

pub async fn get_storage() -> Result<Vec<Record>, Error> {
    DB.select("storage").await
}

pub async fn get_tracks(offset: usize, limit: usize) -> Result<(), Error> {
    let res = DB.query("SELECT genre, duration, title, album.name as album, album.release_date as release_date, artist.name as artist, string::concat(storage.path, '\\', relative_path, '\\',  filename) as path FROM type::table($table) LIMIT $limit START $offset")
        .bind(("table", "tracks"))
        .bind(("limit", limit))
        .bind(("offset", offset))
        .await?;
    dbg!(res);
    Ok(())
}

pub async fn get_exclude_list() -> Result<Vec<Record>, Error> {
    DB.select("storage").await
}

pub async fn add_storage(path: String) -> Result<(), Error> {

    let req: Result<Vec<Record>, Error> = DB
        .create("storage")
        .content(Storage::new(&path))
        .await;
    match req {
        Ok(records) => {
            if let Some(record) = records.get(0).cloned() {
                let _ = task::spawn(index_music_metadata(
                    record.id.clone(),
                    path.clone(),
                    Vec::new(),
                ));
            }
            Ok(())
        }
        Err(err) => Err(err),
    }
}

pub async fn add_track(track: Track) -> Result<Vec<Record>, Error> {
    DB.create("tracks").content(track).await
}

pub async fn add_album(track: Album) -> Result<Vec<Record>, Error> {
    DB.create("albums").content(track).await
}

pub async fn add_artist(track: Artist) -> Result<Vec<Record>, Error> {
    DB.create("artists").content(track).await
}


pub async fn get_all_tracks() -> Result<usize, Error> {
    let result: Vec<Size> = DB.query("SELECT count() FROM type::table($table) GROUP ALL")
                            .bind(("table", "tracks"))
                            .await?.take(0)?;
    Ok(match result.get(0) {
        Some(value) => value.count,
        None => 0,
    })
}

use lofty::{
    file::{AudioFile, TaggedFileExt},
    probe::Probe,
    tag::{Accessor, Tag},
};
use tokio::{fs, task};


async fn index_music_metadata(dir_id: Thing, dir_path: String, excluded: Vec<&str>) {
    let _exclude: Vec<PathBuf> = excluded.into_iter().map(PathBuf::from).collect();

    let absolute_dir = PathBuf::from(&dir_path);

    let mut stack = vec![PathBuf::from(dir_path)];

    while let Some(dir) = stack.pop() {
        let mut entries = fs::read_dir(&dir).await.unwrap();
        let _ = DB.query("BEGIN;");
        let relative = dir.strip_prefix(&absolute_dir).unwrap().to_str().unwrap().to_string();
        while let Some(entry) = entries.next_entry().await.unwrap() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path.clone());
            } else if path.is_file() {
                let file = Probe::open(&path)
                    .unwrap()
                    .guess_file_type()
                    .unwrap()
                    .read();
                let Ok(tagged_file) = file else {
                    warn!("Skipped {:?}", path);
                    continue;
                }; 

                let props = tagged_file.properties();

                let tag: Option<&Tag> = match tagged_file.primary_tag() {
                    Some(primary_tag) => Some(primary_tag),
                    None => Some(tagged_file.first_tag().expect("ERROR: No tags found!")),
                };

               
                let track = match tag {
                    Some(tags) => {
                        let artist: Option<Thing>  = match tags.artist() {
                            Some(artist_name) => 
                                { 
                                    let records = add_artist(
                                        Artist{ id: None, name: artist_name.into_owned(), country: None, links: None }
                                    ).await.unwrap();
                                    if let Some(record) = records.get(0).cloned() {
                                        Some(record.id)
                                    } else {
                                        None
                                    }
                                }
                            None => None
                        };
                        let album: Option<Thing>  = match tags.album() {
                            Some(album_name) => 
                                { 
                                    let records = add_album(
                                    Album{id: None, name: album_name.into_owned(), artist: None, release_date: None, duration: 0 }
                                    ).await.unwrap();
                                    if let Some(record) = records.get(0).cloned() {
                                        Some(record.id)
                                    } else {
                                        None
                                    }
                                }
                            None => None
                        };
                        add_track(Track {
                            id: None,
                            title: cts(tags.title(), path.file_stem().unwrap().to_str()),
                            artist: artist,
                            album: album,
                            release_date: None,
                            duration: props.duration().as_secs().into(),
                            track_number: None,
                            storage: dir_id.clone(),
                            relative_path: relative.clone(),
                            filename: path.file_name().unwrap().to_str().unwrap().to_string(),
                            is_instrumental: None,
                            is_podcast: None,
                            is_genuine: None,
                            genre: None,
                            subgenre: None,
                            language: None,
                        }).await
                    }
                    None => {
                        add_track(Track {
                            id: None,
                            title: path.file_stem().unwrap().to_str().unwrap().to_string(),
                            artist: None,
                            album: None,
                            release_date: None,
                            duration: props.duration().as_secs().into(),
                            track_number: None,
                            storage: dir_id.clone(),
                            relative_path: path.strip_prefix(&dir).unwrap().to_str().unwrap().to_string(),
                            filename: path.file_name().unwrap().to_str().unwrap().to_string(),
                            is_instrumental: None,
                            is_podcast: None,
                            is_genuine: None,
                            genre: None,
                            subgenre: None,
                            language: None,
                    }).await
                    }
                };

                
            }
        }
        let _ = DB.query("COMMIT;");
    }
}


fn cts(option: Option<Cow<str>>, default: Option<&str>) -> String {
    match (option, default) {
        (Some(cow), _) => cow.into_owned(),
        (None, Some(default_str)) => default_str.to_string(),
        (None, None) => String::new(),
    }
}