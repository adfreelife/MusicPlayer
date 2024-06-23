use serde::{Deserialize, Serialize};
use surrealdb::sql::{Datetime, Number, Thing};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Record {
    #[allow(dead_code)]
    pub id: Thing,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Size {
    pub count: usize
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Storage {
    pub id: Option<String>,
    pub path: String,
    pub is_active: bool,
    pub is_excluded: bool,
    pub indexed: Datetime,
}

impl Storage {
    pub fn new(path: &str) -> Self {
        Self {
            id: None, 
            path: path.to_string(), 
            is_active: true, 
            is_excluded: false, 
            indexed: Datetime::default()
        } 
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Track {
    pub id: Option<Thing>,
    pub title: String,
    pub artist: Option<Thing>,
    pub album: Option<Thing>,
    pub release_date: Option<Datetime>,
    pub duration: u64, // in seconds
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

#[derive(Debug, Serialize, Deserialize)]
pub struct Lyrics {
    pub lyrics_format: Option<String>,
    pub lyrics: Option<String>,
    pub language: Option<Thing>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct History {
    pub song: Thing,
    pub time: Datetime,
    pub device: Thing
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Device {
    pub id: Option<Thing>,
    pub device_name: Option<String>,
    pub device_os: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Album {
    pub id: Option<String>,
    pub name: String,
    pub artist: Option<Thing>,
    pub release_date: Option<Datetime>,
    pub duration: usize, // in seconds
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Artist {
    pub id: Option<String>,
    pub name: String,
    pub country: Option<String>,
    pub links: Option<Thing>,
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
    pub id: Option<String>,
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

