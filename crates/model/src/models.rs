use serde::{Deserialize, Serialize};
use surrealdb::sql::{Datetime, Number, Thing};

#[derive(Debug, Serialize, Deserialize)]
pub struct Record {
    #[allow(dead_code)]
    id: Thing,
}


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Storage {
    id: Option<String>,
    path: String,
    active: bool,
    indexed: Datetime,
}

impl Storage {
    pub fn new(path: String) -> Self {
        Self {
            id: None,
            path: path,
            active: true,
            indexed: Datetime::default()
        }
    }
}


#[derive(Debug, Serialize, Deserialize)]
pub struct Track {
    id: Option<String>,
    title: String,
    artist: Option<Thing>,
    album: Option<Thing>,
    release_date: Option<Datetime>,
    duration: Number, // in seconds
    track_number: Option<Number>,

    storage: Thing,
    relative_path: String,
    filename: String,

    is_instrumental: Option<bool>,
    is_podcast: Option<bool>,
    is_genuine: Option<bool>,

    genre: Option<Thing>,
    subgenre: Option<Thing>,
    language: Option<Thing>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Play_Count {
    play_count: Option<Number>,
    device_id: Option<String>,
    device_name: Option<String>,
    device_os: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Lyrics {
    lyrics_format: Option<String>,
    lyrics: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Album {
    id: Option<String>,
    album: Option<String>,
    album_artist: Option<Thing>,
    album_release_date: Option<Datetime>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Artist {
    id: Option<String>,
    name: Option<String>,
    members: Option<Thing>,
    country: Option<String>,
    links: Option<Thing>,
}

#[derive(Debug, Serialize, Deserialize)]
pub enum Antigen {
    A,B,AB,O
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BloodType {
    antigen: Option<Antigen>,
    rh_factor: Option<bool>,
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
    id: Option<String>,
    name: Option<String>,
    status: Option<bool>,
    gender: Option<bool>,
    links: Option<Thing>,

    // for creeps
    full_name: Option<String>,
    native_name: Option<String>,
    hometown: Option<String>,
    country: Option<String>,
    birthday: Option<Datetime>,
    height: Option<Number>,
    weight: Option<Number>,
    blood_type: Option<BloodType>,
    languages: Option<Thing>,
    fandom: Option<String>,
    zodiac: Option<Zodiac>,
    cnzodiac: Option<CNZodiac>,
    debut: Option<Datetime>,
    education: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Extras {
    credits: Option<String>,
    publisher: Option<String>,
    record_label: Option<String>,
    keywords: Option<String>,
    links: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct History {
    song: Thing,
    time: Datetime
}
