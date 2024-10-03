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
use std::sync::LazyLock;
use rand::{seq::SliceRandom, thread_rng, Rng};

use std::{
    fs::File,
    future::Future,
    io::{BufReader},
    path::PathBuf,
};
use surrealdb::{
    engine::local::Db, error::Api, sql::{self, Datetime, Id, Thing, Value}, Error, RecordId, Response, Surreal
};
use tokio::{
    fs,
    task::{self, JoinError, JoinHandle},
};

#[cfg(not(debug_assertions))]
use surrealdb::engine::local::SurrealKV;


#[cfg(debug_assertions)]
use surrealdb::engine::local::Mem;

use crate::db::models::Playlist;

use super::models::{Album, Artist, History, Record, Storage, Track, Track_Player};


//static DB: LazyLock<Surreal<Any>> = LazyLock::new(Surreal::init);

static DB: LazyLock<Surreal<Db>> = LazyLock::new(Surreal::init);


pub async fn init() -> Result<(), Error> {

    #[cfg(not(debug_assertions))]
    DB.connect::<SurrealKV>(get_default_path()).await?;
    #[cfg(debug_assertions)]
    DB.connect::<Mem>(()).await?;

    DB.use_ns("local").use_db("music").await?;

    let id = RecordId::from(("playlist", "LIKED"));
    let record: Option<Record> = DB.select(id.clone()).await?;
    if record.is_none() {
        let _: Option<Record> = DB.create(id).content(Playlist::new("LIKED".to_owned())).await?;
    }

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
    let liked: RecordId = RecordId::from(("playlist", "LIKED"));
    let track: Option<Track_Player> = DB.query(r#"SELECT id, id IN type::thing($playlist).songs AS liked, duration, title, album as album_id, artist as artist_id, album.name as album, artist.name as artist, string::concat(storage.path, "\\", relative_path, "\\",  filename) as path FROM type::thing($id)"#)
                            .bind(("id",id)).bind(("playlist", liked)).await?.take(0)?;
    Ok(track)
}

pub async fn get_track_random(playlist: Option<Thing>) -> Result<Option<Thing>,Error>{



    //let record = DB.query(r#"SELECT id FROM type::table($table) START $start LIMIT 1"#).bind(("start", )).bind(("table", "tracks")).await?.take("id")?;
    
    match dbg!(playlist) {
        Some(playlist_id) => {
            let tracks: Vec<Thing> = DB.query("SELECT tracks FROM type::thing($id)").bind(("id", playlist_id)).await?.take("tracks")?;
            let mut rng = thread_rng();
            Ok(tracks.choose(&mut rng).or(None).cloned())
        },
        _ => {

            let mut rng = rand::thread_rng();
            match dbg!(get_track_count().await) {
                Ok(amount) => {
                    let random_index: usize = rng.gen_range(0..amount).try_into().unwrap_or(0);
                    let id: Option<Thing> = DB.query("SELECT id FROM type::table($table) START $offset LIMIT 1").bind(("table", "tracks")).bind(("offset", dbg!(random_index))).await?.take("id")?;
                    Ok(id)
                },
                Err(err) =>  Err(err),
            }
            
        }
    }
}

pub async fn add_history(song: Thing) -> Result<(), Error> {
    let id = RecordId::from(("history", Id::ulid().to_string()));
    let _: Option<Record> = DB.create(id).content(History::new(song)).await?;
    Ok(())
}


pub async fn get_history_offset(offset: usize) -> Result<Option<Thing>, Error> {
    let res: Option<Thing> = DB.query("SELECT song FROM type::table($table) LIMIT 1 START $offset").bind(("table", "history")).bind(("offset", offset) ).await?.take("song")?;
    Ok(res)
}

pub async fn new_playlist(name: String) -> Result<(), Error> {
    let _: Option<Record> = DB.create("playlist").content(Playlist::new(name)).await?;
    Ok(())
}

pub async fn in_liked(song: Thing) -> Result<bool, Error> {
    let id: RecordId = RecordId::from(("playlist", "LIKED"));
    let query: Option<bool> = DB.query("SELECT type::thing($song) IN songs AS liked FROM type:thing($playlist)").bind(("playlist", id)).bind(("song", song)).await?.take("liked")?;

    if let Some(output) = query {
        Ok(output)
    }else {
        Ok(false)
    }
}

pub async fn add_to_liked(song: Thing) -> Result<(), Error> {
    let id: RecordId = RecordId::from(("playlist", "LIKED"));
    let _: Option<Record> = DB.query("UPDATE type::thing($playlist) SET songs += type::thing($song) WHERE type::thing($song) NOT IN songs").bind(("playlist", id)).bind(("song", song)).await?.take(0)?;
    Ok(())
} 

pub async fn remove_from_liked(song: Thing) -> Result<(), Error> {
    let id: RecordId = RecordId::from(("playlist", "LIKED"));
    let _: Option<Record> = DB.query("UPDATE type::thing($playlist) SET songs -= type::thing($song)").bind(("playlist", id)).bind(("song", song)).await?.take(0)?;
    Ok(())
}

pub async fn add_to_playlist(playlist: Thing, song: Thing) -> Result<(), Error> {
    let _: Option<Record> = DB.query("UPDATE type::thing($playlist) SET songs += type::thing($song) WHERE type::thing($song) NOT IN songs").bind(("playlist", playlist)).bind(("song", song)).await?.take(0)?;
    Ok(())
}

pub async fn remove_from_playlist(playlist: Thing, song: Thing) -> Result<(), Error> {
    let _: Option<Record> = DB.query("UPDATE type::thing($playlist) SET songs -= type::thing($song)").bind(("playlist", playlist)).bind(("song", song)).await?.take(0)?;
    Ok(())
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

pub async fn get_tracks(offset: usize, limit: usize) -> Result<Vec<Track>, Error> {
    let res = DB.query("SELECT * FROM type::table($table) LIMIT $limit START $offset").bind(
                          ("table", "tracks")).bind(("limit", limit)).bind(("offset", offset)).await?.take(0)?;
    Ok(res)
}

pub async fn get_tracks_player(offset: i64, limit: i64) -> Result<Vec<Track_Player>, Error> {
    let id: RecordId = RecordId::from(("playlist", "LIKED"));

    let res = DB.query(r#"SELECT id, id IN type::thing($playlist).songs AS liked, duration, title, album as album_id, artist as artist_id, album.name as album, artist.name as artist, string::concat(storage.path, "\\", relative_path, "\\",  filename) as path FROM type::table($table) LIMIT $limit START $offset"#).bind(
                          ("table", "tracks")).bind(("playlist", id)).bind(("limit", limit)).bind(("offset", offset)).await?.take(0)?;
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

pub async fn get_track_count() -> Result<i64, Error> {
    let result: Option<i64> = DB.query("count(SELECT * FROM type::table($table))").bind(
                            ("table", "tracks")).await?.take(0)?;

    
    Ok(result.unwrap_or(0))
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
                                match add_artist(Artist::new(artist_name.into_owned(), None, None)).await {
                                    Ok(record) => Some(record.id),
                                    Err(_) => None,
                                }
                                
                            }
                            None => None,
                        };
                        let album_id: Option<Thing> = match tags.album() {
                            Some(album_name) => {
                                match add_album(Album::new(album_name.into_owned(),None, None, 0)).await {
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

