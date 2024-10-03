use std::{borrow::Cow, path::PathBuf};

use serde::{Deserialize, Serialize};
use surrealdb::{sql::{Datetime, Id, Number, Thing}, RecordId};
use lofty::{properties::FileProperties, tag::{Accessor, Tag}};
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Record {
    #[allow(dead_code)]
    pub id: Thing,
}


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Storage {
    pub id: Option<Thing>,
    pub path: String,
    pub is_active: bool,
    pub is_excluded: bool,
}

impl Storage {
    pub fn new(path: &str) -> Self {
        Self {
            id: None, 
            path: path.to_string(), 
            is_active: true, 
            is_excluded: false, 
        } 
    }

    pub fn excluded(path: &str) -> Self {
        Self {
            id: None, 
            path: path.to_string(), 
            is_active: true, 
            is_excluded: true, 
        } 
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Track_Player {
    pub id: Option<Thing>,
    pub title: Option<String>,
    pub path: Option<String>,
    pub duration: Option<u128>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub artist_id: Option<Thing>,
    pub album_id: Option<Thing>,
    pub liked: bool
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Track {
    pub id: Option<Thing>,
    pub changed: Datetime,
    pub added: Datetime,
    pub title: String,
    pub artist: Option<Thing>,
    pub album: Option<Thing>,
    pub release_date: Option<Datetime>,
    pub duration: u128, // in seconds
    pub track_number: Option<Number>,

    pub storage: Thing,
    pub relative_path: String,
    pub filename: String,

    pub is_instrumental: Option<bool>,
    pub is_podcast: Option<bool>,
    pub is_genuine: Option<bool>,

    pub genre: Option<Thing>,
    pub subgenre: Option<Thing>,
    pub language: Option<Thing>,
}

impl Track {
    pub fn from_path(title: String, path: PathBuf, props: &FileProperties, dir_id: &Thing, relative_path: &String, artist_id: Option<Thing>, album_id: Option<Thing>) -> Self{
        Track {
            id: None,
            changed: Datetime::default(),
            added: Datetime::default(),
            title: title,
            artist: artist_id,
            album: album_id,
            release_date: None,
            duration: props.duration().as_millis().into(),
            track_number: None,
            storage: dir_id.clone(),
            relative_path: relative_path.clone(),
            filename: path.file_name().unwrap().to_str().unwrap().to_string(),
            is_instrumental: None,
            is_podcast: None,
            is_genuine: None,
            genre: None,
            subgenre: None,
            language: None,
        }

    }
    pub fn from_tags(path: PathBuf, tags: &Tag, props: &FileProperties, dir_id: &Thing, relative_path: &String, artist_id: Option<Thing>, album_id: Option<Thing>) -> Self{
        Track {
            id: None,
            changed: Datetime::default(),
            added: Datetime::default(),
            title: cts(tags.title(), path.file_stem().unwrap().to_str()),
            artist: artist_id,
            album: album_id,
            release_date: None,
            duration: props.duration().as_millis().into(),
            track_number: None,
            storage: dir_id.clone(),
            relative_path: relative_path.clone(),
            filename: path.file_name().unwrap().to_str().unwrap().to_string(),
            is_instrumental: None,
            is_podcast: None,
            is_genuine: None,
            genre: None,
            subgenre: None,
            language: None,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Lyrics {
    pub lyrics_format: Option<String>,
    pub lyrics: Option<String>,
    pub language: Option<Thing>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct Playlist {
    pub id: Option<Thing>,
    pub name: String,
    pub songs: Vec<Thing>,
    pub created: Datetime,
}

impl Playlist {
    pub fn new(name: String) -> Self {
        Self {
            id: None,
            created: Datetime::default(),
            name: name,
            songs: Vec::new()
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct History {
    pub id: Option<Thing>,
    pub song: Thing,
    pub time: Datetime,
    pub device: Option<Thing>
}

impl History {
    pub fn new(song: Thing) -> Self {

        Self {
            id: None,
            song: song,
            time: Datetime::default(),
            device: None
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Device {
    pub id: Option<Thing>,
    pub device_name: Option<String>,
    pub device_os: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Album {
    pub id: Option<Thing>,
    pub added: Datetime,
    pub name: String,
    pub artist: Option<Thing>,
    pub release_date: Option<Datetime>,
    pub duration: i64, // in seconds
}

impl Album {
    pub fn new(name: String, artist: Option<Thing>, release_date: Option<Datetime>, duration: i64) -> Self {
        Self {
            id: None,
            added: Datetime::default(),
            name: name,
            artist: artist,
            release_date: release_date,
            duration: duration
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Artist {
    pub id: Option<Thing>,
    pub added: Datetime,
    pub name: String,
    pub country: Option<String>,
    pub links: Option<Thing>,
}

impl Artist {
    pub fn new(name: String, country: Option<String>, links: Option<Thing>) -> Self {
        Self {
            id: None,
            added: Datetime::default(),
            name: name,
            country: country,
            links: links
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub enum Antigen {
    A,B,AB,O
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BloodType {
    pub antigen: Option<Antigen>,
    pub rh_factor: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize)]
pub enum Zodiac {
    Aries, Taurus, Gemini, Cancer, Leo, Virgo,
    Libra, Scorpio, Sagittarius, Capricorn, Aquarius, Pisces
}

#[derive(Debug, Serialize, Deserialize)]
pub enum CNZodiac {
    Rat, Ox, Tiger, Rabbit, Dragon, Snake, 
    Horse, Goat, Monkey, Rooster, Dog, Pig
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Member {
    pub id: Option<Thing>,
    pub added: Datetime,
    pub name: Option<String>,
    pub status: Option<bool>,
    pub gender: Option<bool>,
    pub links: Option<Thing>,

    // for creeps
    pub full_name: Option<String>,
    pub native_name: Option<String>,
    pub hometown: Option<String>,
    pub country: Option<String>,
    pub birthday: Option<Datetime>,
    pub height: Option<usize>,
    pub weight: Option<usize>,
    pub blood_type: Option<BloodType>,
    pub languages: Option<Thing>,
    pub fandom: Option<String>,
    pub zodiac: Option<Zodiac>,
    pub cnzodiac: Option<CNZodiac>,
    pub debut: Option<Datetime>,
    pub education: Option<String>,
}

fn cts(option: Option<Cow<str>>, default: Option<&str>) -> String {
    match (option, default) {
        (Some(cow), _) => cow.into_owned(),
        (None, Some(default_str)) => default_str.to_string(),
        (None, None) => String::new(),
    }
}
