use dioxus::{
    hooks::{use_signal},
    prelude::{consume_context, provide_context, use_hook},
    signals::{Readable, Signal, Writable},
};
use lofty::{
    file::{AudioFile, TaggedFileExt},
    probe::Probe,
    tag::{Accessor, Tag},
};
use once_cell::sync::Lazy;

use std::{
    fs::File,
    future::Future,
    io::{BufReader},
    path::PathBuf,
};
use surrealdb::{
    engine::local::Db, error::Api, sql::{self, Datetime, Thing, Value}, Error, Response, Surreal
};
use tokio::{
    fs,
    task::{self, JoinError, JoinHandle},
};

#[cfg(not(debug_assertions))]
use surrealdb::engine::local::SurrealKV;

#[cfg(debug_assertions)]
use surrealdb::engine::local::Mem;

use super::models::{Album, Artist, Record, Size, Storage, Track, Track_Player};

static DB: Lazy<Surreal<Db>> = Lazy::new(Surreal::init);


pub struct Dilema {
    id: Thing,
    similarity: Vec<Thing>,
}

impl Dilema {
    fn new(id: Thing, similarity: Vec<Thing>) -> Self {
        Self { id, similarity }
    }

    fn dilema(&self) -> &str {
        &self.id.tb
    }

    fn options(&self) -> &Vec<Thing> {
        &self.similarity
    }
}

pub struct BgTasks {
    tasks: Vec<JoinHandle<Result<(), JoinError>>>,
    pub dilema: Vec<Dilema>,
}

impl BgTasks {
    pub fn new() -> Self {
        Self {
            tasks: Vec::new(),
            dilema: Vec::new(),
        }
    }
}

add_context!(BgTasks::new());
use_context!(get_bg_tasks, UseBgTasks, {data: Signal<BgTasks>});

impl UseBgTasks {
    fn add_dilema_param(&mut self, id: Thing, similarity: Vec<Thing>) {
        self.data.write().dilema.push(Dilema::new(id, similarity));
    }
    fn add_dilema(&mut self, dilema: Dilema) {
        self.data.write().dilema.push(dilema);
    }

    fn add_task<F>(&mut self, fut: F)
    where
        F: Future<Output = Result<(), JoinError>> + Send + 'static,
    {
        let handle = task::spawn(fut);
        self.data.write().tasks.push(handle)
    }

    pub fn task_amount(&mut self) -> usize {
        self.data.read().tasks.len()
    }

    pub async fn check_all_finished(&mut self) -> usize {
        let bg = &self.data.read();
        let mut size = bg.tasks.len();
        for handle in &bg.tasks {
            if !handle.is_finished() {
                return size;
            }
            size -= 1;
        }
        //let _ = DB.query("COMMIT").await;
        0
    }
}

pub async fn get_track(id: Thing) -> Result<Option<Track_Player>, Error> {
    let track: Option<Track_Player> = DB.query(r#"SELECT duration, title, album as album_id, artist as artist_id, album.name as album, artist.name as artist, string::concat(storage.path, "\\", relative_path, "\\",  filename) as path FROM type::thing($id)"#)
                            .bind(("id",id)).await?.take(0)?;
    Ok(track)
}

pub async fn get_track_random(playlist: Option<Thing>) -> Result<Thing,Error>{
    let record: Option<Record> = match dbg!(playlist) {
        //Some(playlist_id) => DB.query("SELECT id FROM type::thing($id) ORDER BY rand() LIMIT 1").bind(("id", playlist_id)).await?.take("id"),
        _ => DB.query("SELECT id FROM type::table($table) ORDER BY rand() LIMIT 1").bind(("table", "tracks")).await?.take(0)?,
    };
    match record {
        Some(record_id) => Ok(record_id.id),
        None => Err(Error::Api(Api::Query("Error".to_owned()))),
    }
}

pub async fn get_tracks_random(amount: usize, playlist: Option<Thing>) -> Result<Vec<Thing>,Error>{
    match dbg!(playlist) {
        //Some(playlist_id) => DB.query("SELECT id FROM type::thing($id) ORDER BY rand() LIMIT $limit").bind(("id", playlist_id)).bind(("limit", amount)).await?.take("id"),
        _ => DB.query("SELECT id FROM type::table($table) ORDER BY rand() LIMIT $limit").bind(("table", "tracks")).bind(("limit", amount)).await?.take("id"),
    }
}

pub async fn init() -> Result<(), Error> {
    #[cfg(not(debug_assertions))]
    DB.connect::<SurrealKV>(get_default_path()).await?;
    #[cfg(debug_assertions)]
    DB.connect::<Mem>(()).await?;

    DB.use_ns("local").use_db("music").await?;

    dbg!("Connected to db");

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

pub async fn has_storage_option() -> Result<bool, Error> {
    let data: Vec<Storage> = DB.select("storage").await?;
    if data.len() == 0 {
        return Ok(false);
    }
    Ok(true)
}

pub async fn get_storage_active_list() -> Result<Vec<Storage>, Error> {
    let res: Vec<Storage> = DB.query("SELECT * FROM type::table($table) WHERE is_active = true AND is_excluded = false").bind(("table", "storage") ).await?.take(0)?;
    Ok(res)
}

pub async fn get_storage_exclude_list() -> Result<Vec<Storage>, Error> {
    let res: Vec<Storage> = DB.query("SELECT * FROM type::table($table) WHERE is_active = true AND is_excluded = true").bind(
                            ("table", "storage")).await?.take(0)?;
    Ok(res)
}

pub async fn count_tracks() -> Result<usize, Error> {
    let res: Option<usize> = DB.query("count(SELECT * from type::table($table))").bind(
                          ("table", "tracks")).await?.take(0)?;
    Ok(res.unwrap_or(0))
}

pub async fn get_tracks(offset: usize, limit: usize) -> Result<Vec<Track>, Error> {
    let res = DB.query("SELECT * FROM type::table($table) LIMIT $limit START $offset").bind(
                          ("table", "tracks")).bind(("limit", limit)).bind(("offset", offset)).await?.take(0)?;
    Ok(res)
}

pub async fn exclude_storage(path: String) -> Result<(), Error> {
    let req: Option<Record> = DB.create("storage").content(Storage::excluded(&path)).await?;
    Ok(())
}

pub async fn add_bulk_storage(storages: Vec<Storage>) -> Result<(), Error> {
    for storage in storages {
        let req: Option<Record> = DB.create("storage").content(storage).await?;
    }
    Ok(())
}

pub async fn add_storage(path: String) -> Result<(), Error> {
    let req: Option<Record> = DB.create("storage").content(Storage::new(&path)).await?;
    Ok(())
}

pub async fn check_import() -> Result<(), Error> {
    Ok(())
}

pub async fn reimport() -> Result<(), Error> {
    let _artists: Vec<Artist> = DB.delete("artists").await?;
    let _tracks: Vec<Track> = DB.delete("tracks").await?;
    let _albums: Vec<Album> = DB.delete("albums").await?;
    let _ = import_all().await?;
    Ok(())
}

pub async fn import_all() -> Result<(), Error> {
    let active: Vec<Storage> = get_storage_active_list().await?;
    let excluded: Vec<PathBuf> = get_storage_exclude_list()
        .await?
        .into_iter()
        .map(|element| PathBuf::from(element.path))
        .collect();

    let mut task: UseBgTasks = get_bg_tasks();
    //let _ = DB.query("BEGIN");
    for storage in active {
        if let Some(id) = storage.id {
            task.add_task(task::spawn(index_music_metadata(
                id.clone(),
                storage.path.clone(),
                excluded.clone(),
            )));
        }
    }

    Ok(())
}

pub async fn add_track(track: Track) -> Result<Option<Record>, Error> {
    DB.create("tracks").content(track).await
    //create!("tracks",track)
    /*
    check if there is allready a track with the same name, artist & album

        let records: Vec<Artist> = query!{"SELECT * FROM type::table($table) WHERE title = $name AND album = type::thing($album)"
                                   ("table", "tracks"), ("name", &track.title),("album", &track.album)}?
                                   .take(0)?;

        match records.len() {
            1 => {
                if let Some(existing_id) = &records[0].id {
                    return Ok(vec![Record {
                        id: existing_id.clone(),
                    }]);
                }
                return Err(Error::Api(Api::Query("Error".to_owned())));
            }
            _ => {
                let records: Vec<Record> = query!{"SELECT * FROM type::table($table) WHERE title ~ $name AND album = type::thing($album)"
                                   ("table", "tracks"), ("name", &track.title),("album", &track.album)}?
                                   .take(0)?;


                let dilema: Vec<Record> = create!("tracks",track)?;

                if records.len() > 0 {

                    let mut task = GetBgTasks();
                    task.add_dilema(dilema[0].id.clone(), records))
                }

                return Ok(dilema)
            }
        }
    */
}

pub async fn add_artist(artist: Artist) -> Result<Record, Error> {
    let records: Vec<Artist> = DB.query("SELECT * FROM type::table($table) WHERE name = $name")
    .bind(("table","artists"))
    .bind(("name", artist.name.clone())).await?.take(0)?;
    
    match records.len() {
        1 => {
            if let Some(existing_id) = &records[0].id {
                return Ok(Record {
                    id: existing_id.clone(),
                });
            }
            return Err(Error::Api(Api::Query("Error".to_owned())));
        }
        _ => {
            let records: Vec<Record> = DB.query("SELECT * FROM type::table($table) WHERE name ~ $name").bind( 
                                       ("table", "artists")).bind(("name", artist.name.clone())).await?
                                       .take(0)?;

            let dilema: Option<Record> = DB.create("artists").content(artist).await?;
            /*
                        if records.len() > 0 {

                            let mut task = GetBgTasks();
                            task.add_dilema(dilema[0].id.clone(), records))
                        }
            */
            return Ok(dilema.unwrap());
        }
    }
}

pub async fn add_album(album: Album) -> Result<Record, Error> {
    // artist check
    let records: Vec<Artist> = DB.query("SELECT * FROM type::table($table) WHERE name = $name").bind(
                               ("table", "albums")).bind(("name", album.name.clone())).await?
                               .take(0)?;

    match records.len() {
        1 => {
            if let Some(existing_id) = &records[0].id {
                return Ok(Record {
                    id: existing_id.clone(),
                });
            }
            return Err(Error::Api(Api::Query("Error".to_owned())));
        }
        _ => {
            let records: Vec<Record> = DB.query("SELECT * FROM type::table($table) WHERE name ~ $name").bind(
                                       ("table", "albums")).bind(("name", album.name.clone())).await?
                                       .take(0)?;

            let dilema: Option<Record> = DB.create("albums").content(album).await?;
            /*
                        if records.len() > 0 {

                            let mut task = GetBgTasks();
                            task.add_dilema(dilema[0].id.clone(), records))
                        }
            */
            return Ok(dilema.unwrap());
        }
    }
}

pub async fn get_all_tracks() -> Result<usize, Error> {
    let result: Vec<Size> = DB.query("SELECT count() FROM type::table($table) GROUP ALL").bind(
                            ("table", "tracks")).await?.take(0)?;

    Ok(match result.get(0) {
        Some(value) => value.count,
        None => 0,
    })
}

async fn index_music_metadata(dir_id: Thing, dir_path: String, excluded: Vec<PathBuf>) {
    let absolute_dir = PathBuf::from(&dir_path);

    let mut stack = vec![PathBuf::from(dir_path)];

    while let Some(dir) = stack.pop() {
        let mut entries = fs::read_dir(&dir).await.unwrap();

        let relative = dir
            .strip_prefix(&absolute_dir)
            .unwrap()
            .to_str()
            .unwrap()
            .to_string();
        while let Some(entry) = entries.next_entry().await.unwrap() {
            let path = entry.path();
            if excluded.contains(&path) {
                continue;
            }
            if path.is_dir() {
                stack.push(path.clone());
            } else if path.is_file() {
                let Ok(file) = File::open(&path) else {
                    continue;
                };

                let reader = BufReader::new(&file);
                let probe = Probe::new(reader).guess_file_type().unwrap().read();

                let Ok(tagged_file) = probe else {
                    //warn!("Skipped {:?}", path);
                    continue;
                };

                let props = tagged_file.properties();

                let tag: Option<&Tag> = tagged_file.primary_tag().or(tagged_file.first_tag());

                

                let _track = match tag {
                    Some(tags) => {
                        let artist_id: Option<Thing> = match tags.artist() {
                            Some(artist_name) => {
                                match add_artist(Artist {
                                    id: None,
                                    added: Datetime::default(),
                                    name: artist_name.into_owned(),
                                    country: None,
                                    links: None,
                                }).await {
                                    Ok(record) => Some(record.id),
                                    Err(_) => None,
                                }
                                
                            }
                            None => None,
                        };
                        let album_id: Option<Thing> = match tags.album() {
                            Some(album_name) => {
                                match add_album(Album {
                                    id: None,
                                    added: Datetime::default(),
                                    name: album_name.into_owned(),
                                    artist: None,
                                    release_date: None,
                                    duration: 0,
                                })
                                .await {
                                    Ok(record) => Some(record.id),
                                    Err(_) => None,
                                }
                            }
                            None => None,
                        }; 
                        add_track( Track::from_tags(path, tags, props, &dir_id, &relative, artist_id, album_id))
                        .await
                    }
                    None => {
                        let title = path.file_stem().unwrap().to_str().unwrap().to_string();
                        add_track(Track::from_path(title, path, props, &dir_id, &relative, None, None))
                        .await
                    }
                };
            }
        }
    }
    
}

