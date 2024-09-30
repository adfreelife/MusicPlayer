use dioxus::{hooks::use_signal, prelude::{consume_context, provide_context, use_hook}, signals::{Readable, Signal, Writable}};
use once_cell::sync::Lazy;
use surrealdb::sql::Thing;
use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink, Source};
use std::{collections::VecDeque, fs::File, pin::Pin, sync::{Arc, Mutex}, thread, time::{Duration, Instant}};
use std::io::BufReader;

use crate::{db::database as DB, gui::gui_elements::{use_gui, CallbackTypes}};

const player_display: &str = "info SONG_NAME ARTIST VLINE ALBUM\n
lyrics LYRICS\n
controls LIKE SHUFFLE PREVIOUS PLAY NEXT REPEAT PLAYLIST_ADD VOLUME POPUP\n
duration PROGRESS CURRENT END";

const playlist_display: &str = "NAME ARTIST ALBUM RELEASE_YEAR GENRE DURATION";

static mut OUTPUT_STREAM: Lazy<(OutputStream, OutputStreamHandle)> = Lazy::new(|| {
    OutputStream::try_default().unwrap()
});

static AUDIO_STREAM: Lazy<Arc<Mutex<Sink>>> = Lazy::new(|| {
    let (_stream, handle) = unsafe { &*OUTPUT_STREAM };
    Arc::new(Mutex::new(Sink::try_new(&handle).unwrap()))
});


#[derive(Clone, Copy)]
pub enum Repeating {
    Yes, No, One
}

impl Repeating {
    pub fn is_yes(&self) -> bool {
        matches!(self, Repeating::Yes)
    }

    pub fn is_no(&self) -> bool {
        matches!(self, Repeating::No)
    }

    pub fn is_one(&self) -> bool {
        matches!(self, Repeating::One)
    }
}

struct Player {
    pub(crate) is_playing: bool,
    pub(crate) track: Option<Thing>,
    pub(crate) queue: VecDeque<Thing>,
    pub(crate) playlist: Option<Thing>,
    pub(crate) volume: usize,
    pub(crate) shuffle: bool,
    pub(crate) repeating: Repeating,
}

impl Player {
    pub fn new() -> Self{
        Self {
            is_playing: false, 
            track: None, 
            queue: VecDeque::new(),
            playlist: None, 
            volume: 100, 
            shuffle: false, 
            repeating: Repeating::Yes,
        }
    }
}




#[derive(Clone, Copy)]
enum Volume {
    Level1,
    Level2,
    Level3,
    Slider
}

#[derive(Clone, Copy)]
enum Shuffle {
    Random, MostPlayed, LeastPlayed
}

#[derive(Clone, Copy)]
enum LyricsType {
    None, Static, Stanza, StanzaLine, Word, Timed
}

struct Settings {
    pub(crate) volume: Volume,
    pub(crate) volume_level: Vec<usize>,
    pub(crate) pref_lyrics_type: LyricsType,
    pub(crate) pref_lyrics_language: String,
    pub(crate) shuffle_type: Shuffle,
    pub(crate) queue_unique: usize,
    pub(crate) history_timout: usize,
}

impl Settings {
    pub fn new() -> Self {
        Self{
            volume: Volume::Level3, 
            volume_level: vec![33,66,100], 
            pref_lyrics_type: LyricsType::StanzaLine,
            pref_lyrics_language: "en".to_string(),
            shuffle_type: Shuffle::Random,
            queue_unique: 10,
            history_timout: 20,
        }
    }
}

add_context!(
    Player::new(), 
    Settings::new()
);

use_context!(use_settings, PlayerSettings, {data: Signal<Settings>});
use_context!(use_player, PlayerInfo, {data: Signal<Player>});

impl PlayerSettings {
    pub fn get_volume_level(&self) -> Volume {
        self.data.read().volume
    } 
}

pub fn init(){
    let mut gui = use_gui();

    let mut player = use_player();
    gui.set_icon("REPEAT".to_string(), player.is_repeating_index()); 
    gui.set_icon("SHUFFLE".to_string(), player.is_shuffle() as usize); 
    gui.set_icon("VOLUME".to_string(), player.volume_index());
    
    gui.add_callback("PLAY".to_string(), CallbackTypes::Other(Box::new(|| {
        let mut player = use_player(); 
        player.play_pause();
    })));

    gui.add_callback("REPEAT".to_string(), CallbackTypes::Icon(Box::new(|index: usize| {
        let mut player = use_player();
        
        match index {
            1 => player.set_repeating(Repeating::Yes),
            2 => player.set_repeating(Repeating::One),
            _ => player.set_repeating(Repeating::No),
        }
    })));

    gui.add_callback("NEXT".to_string(), CallbackTypes::Async(Box::new(|| { 
        let mut player = use_player();
            
            
        Box::pin(player.next_song())
    })));

    gui.add_callback("PREV".to_string(), CallbackTypes::Other(Box::new(|| {
        let mut player = use_player();
        player.prev_song();
    })));

    gui.add_callback("PROGRESS".to_string(), CallbackTypes::Slider(Box::new(|value| {
        let sink = AUDIO_STREAM.lock().unwrap();
        let _ = sink.try_seek(Duration::from_millis(value as u64));
        
    })));

    
}

impl PlayerInfo {
    pub fn set_repeating(&mut self, repeating: Repeating) {
        self.data.write().repeating = repeating;
    }

    pub fn volume_index(&mut self) -> usize {
        let mut settings = use_settings();
        let volume = self.data.read().volume;
        match settings.get_volume_level() {
            Volume::Level1 => {
                if volume > 0 {
                    return 2;
                } else {
                    return 0
                }
            },
            Volume::Level2 =>  {
                match volume {
                    v if v > 50 => 3,
                    v if v > 0  => 1,
                    _ => 0,
                }
            }
            _ => {
                match volume {
                    v if v > 70 => 3,
                    v if v > 35 => 2,
                    v if v > 0  => 1,
                    _ => 0,
                }
            },
        }
    }

    pub fn is_shuffle(&mut self) -> bool {
        self.data.read().shuffle 
    }

    pub fn is_repeating(&mut self) -> Repeating {
        self.data.read().repeating
    }

    pub fn is_repeating_index(&mut self) -> usize {
        match self.data.read().repeating {
            Repeating::Yes => 1,
            Repeating::No => 0,
            Repeating::One => 2,
        }
    }

    pub fn is_playing(&mut self) -> bool {
        self.data.read().is_playing
    }

    pub fn play_pause(&mut self) {
        let sink = AUDIO_STREAM.lock().unwrap();
        if self.is_playing() {
            self.data.write().is_playing = false;
            sink.pause();            
        } else {
            self.data.write().is_playing = true;
            sink.play();
        }
    }

    pub async fn add_next(&mut self, song: Thing) {
        self.data.write().queue.push_front(song);
    }

    pub async fn add_to_queue(&mut self, song: Thing) {
        self.data.write().queue.push_back(song);    
    }


    pub async fn play_selected_song(&mut self, song: Option<Thing>) {
        if let Some(song) = song {
            let track = DB::get_track(song).await;
            match track {
                Ok(track_option) => { 
                if let Some(track) = track_option {

                    let mut gui = use_gui();

                    gui.init_slider("PROGRESS".to_string(), i64::try_from(track.duration).unwrap_or(i64::MAX));
                    gui.set_text("SONG_NAME".to_string(), track.title.into());
                    gui.set_text("ARTIST".to_string(), track.artist.unwrap_or("unknown".to_owned()).into());
                    gui.set_text("ALBUM".to_string(), track.album.unwrap_or("unknown".to_owned()).into());

                    gui.set_bool("LYRICS".to_string(), false);
                    
                    self.data.write().track = track.id;

                    match File::open(track.path.clone()) {
                        Ok(file) => {
                            match Decoder::new(BufReader::new(file)) {
                                Ok(source) => {
                                    let sink = AUDIO_STREAM.lock().unwrap();
                                    sink.clear();
                                    match self.data.read().repeating {
                                        Repeating::One => sink.append(source.repeat_infinite()),
                                        _ => sink.append(source),
                                    };
                                    self.data.write().is_playing = true;
                                    sink.play();
                                    gui.set_icon("PLAY".to_string(), 1);
                                },
                                Err(err) => {dbg!(err);},
                            }
                        },
                        Err(err) => {dbg!(err);},
                    }
                    
                    
                    
                    
                }},
                Err(_) => {},
            } 
        }
    }

    pub async fn song_end(&mut self) {
        let repeating = self.data.read().repeating;
        match repeating {
            Repeating::Yes => {
                self.next_song().await;
            },
            Repeating::No => {
                let sink = AUDIO_STREAM.lock().unwrap();
                self.data.write().is_playing = false;
                sink.pause(); 
            },
            Repeating::One => {},
        }
    }

    pub fn prev_song(&mut self) {
        let sink = AUDIO_STREAM.lock().unwrap();
        
        //sink.append(sink);
    }

    pub async fn next_song(&mut self) {
        let queue_size = use_settings().data.read().queue_unique;
        let queue = self.data.write().queue.pop_front();
        let playlist = self.data.read().playlist.clone();
        match queue {
            Some(value) => {
                self.play_selected_song(Some(value)).await;
                if self.data.read().queue.len() < queue_size {   
                    let result = DB::get_track_random(playlist).await;
                    match result { 
                        Ok(value) => self.data.write().queue.push_back(value),
                        Err(err) => {dbg!(err);},
                    }
                }
                
            },
            None => {
                let result = DB::get_tracks_random(queue_size, playlist).await;
                match result {
                    Ok(value) => self.data.write().queue.extend(value),
                    Err(err) => {dbg!(err);},
                }
                let queue = self.data.write().queue.pop_front();
                if let Some(value) = queue{
                    self.play_selected_song(Some(value)).await;
                }
            },
        };  
           
    }

    pub fn get_selected_playlist(&mut self) -> Option<Thing> {
        self.data.read().playlist.clone()
    }

    pub fn set_selected_playlist(&mut self, playlist: Option<Thing>) {
        self.data.write().playlist = playlist;
    }
}

pub fn get_player() -> impl Iterator<Item = (&'static str, impl Iterator<Item = &'static str>)> {
    player_display.lines()
        .filter_map(|line| {
            let mut parts = line.trim().split_whitespace();
            if let Some(key) = parts.next() {
                Some((key, parts))
            } else {
                None
            }
        })
}

pub fn get_playlist() -> impl Iterator<Item = &'static str> {
    playlist_display.trim().split_whitespace()
}
