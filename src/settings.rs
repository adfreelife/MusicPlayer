use dioxus::{hooks::use_signal, prelude::{consume_context, provide_context, use_hook}, signals::{Readable, Signal, Writable}};

use surrealdb::{sql::Thing, RecordId};
use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink, Source};
use std::{collections::{HashMap, VecDeque}, fs::File, pin::Pin, sync::{LazyLock, Arc, RwLock}, thread, time::{Duration, Instant}};
use std::io::BufReader;

use crate::{db::database as DB, gui::{gui_elements::{IconData, SliderData}, player::{use_player_info}}};

const player_display: &str = "info SONG_NAME ARTIST VLINE ALBUM\n
lyrics LYRICS\n
actions LIKE PLAYLIST_ADD\n
controls PREVIOUS PLAY NEXT REPEAT SHUFFLE VOLUME POPUP\n
duration PROGRESS CURRENT END";

const playlist_display: &str = "TITLE ARTIST ALBUM RELEASE_YEAR GENRE DURATION";

static mut OUTPUT_STREAM: LazyLock<(OutputStream, OutputStreamHandle)> = LazyLock::new(|| {
    OutputStream::try_default().unwrap()
});

static AUDIO_STREAM: LazyLock<Arc<RwLock<Sink>>> = LazyLock::new(|| {
    let (_stream, handle) = unsafe { &*OUTPUT_STREAM };
    Arc::new(RwLock::new(Sink::try_new(&handle).unwrap()))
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


#[derive(Clone, Copy)]
pub enum Shuffle {
    Random, MostPlayed, LeastPlayed
}

#[derive(Clone, Copy)]
pub enum LyricsType {
    None, Static, Stanza, StanzaLine, Word, Timed
}

#[derive(Clone, Copy)]
pub enum Volume {
    Level1,
    Level2,
    Level3,
    Slider
}

#[derive(Clone, Copy)]
pub enum VolumeScale {
    Log, Linear
}

struct Player {
    pub(crate) has_lyrics: bool,
    pub(crate) is_playing: bool,
    pub(crate) track: Option<Thing>,
    pub(crate) queue: VecDeque<Thing>,
    pub(crate) playlist: Option<Thing>,
    pub(crate) volume: usize,
    pub(crate) shuffle: bool,
    pub(crate) repeating: Repeating,
    pub(crate) elements: HashMap<String, SignalTypes>,
    pub(crate) history_offset: usize,
    pub(crate) is_liked: bool
}

struct Settings {
    pub(crate) volume_scale: VolumeScale,
    pub(crate) volume: Volume,
    pub(crate) volume_level: Vec<usize>,
    pub(crate) pref_lyrics_type: LyricsType,
    pub(crate) pref_lyrics_language: String,
    pub(crate) shuffle_type: Shuffle,
    pub(crate) queue_unique: usize,
    pub(crate) history_time: f64,
}

impl Player {
    pub fn new() -> Self{
        Self {
            has_lyrics: false,
            is_playing: false, 
            track: None, 
            queue: VecDeque::new(),
            playlist: None, 
            volume: 50, 
            shuffle: false, 
            repeating: Repeating::Yes,
            elements: HashMap::new(),
            history_offset: 0,
            is_liked: false,
        }
    }
}

impl Settings {
    pub fn new() -> Self {
        Self{
            volume_scale: VolumeScale::Log,
            volume: Volume::Level3, 
            volume_level: vec![33,66,100], 
            pref_lyrics_type: LyricsType::StanzaLine,
            pref_lyrics_language: "en".to_string(),
            shuffle_type: Shuffle::Random,
            queue_unique: 10,
            history_time: 0.2,
        }
    }
}

add_context!(
    Player::new(), 
    Settings::new()
);

use_context!(use_player, PlayerInfo, {data: Signal<Player>, settings: Signal<Settings> });

/* SETTINGS GETTERS */
impl PlayerInfo {
    pub fn get_volume_level(&self) -> Volume {
        self.settings.read().volume
    } 

    pub fn get_volume_1(&self) -> usize {
        self.settings.read().volume_level[0]
    }

    pub fn get_volume_2(&self) -> usize {
        self.settings.read().volume_level[1]
    }

    pub fn get_volume_3(&self) -> usize {
        self.settings.read().volume_level[2]
    }

    pub fn get_volume_scale(&self) -> VolumeScale {
        self.settings.read().volume_scale
    }

    pub fn get_history_ratio(&self) -> f64 {
        self.settings.read().history_time
    }
}

/* VOLUME */
fn log_volume(value: usize) -> f32 {
    let value: f32 = value as f32 / 105.0;

    -(-value.powi(2) + 1.0).log10()
}

fn linear_volume(value: usize) -> f32 {
    (value as f32 / 100.0)
}

impl PlayerInfo {

    pub fn set_volume(&mut self, value: usize) {
        let value = value.clamp(0, 100);
        self.data.write().volume = value;
        let sink = AUDIO_STREAM.write().unwrap();
        sink.set_volume( match self.get_volume_scale(){
                            VolumeScale::Log => log_volume(value),
                            VolumeScale::Linear => linear_volume(value),
                        }.clamp(0.0, 1.0));
        
    }

    pub fn volume_change(&mut self, index: usize) -> isize {
        match self.get_volume_level() {
            Volume::Level1 => {
                if index == 0 {
                    self.set_volume(0);
                    0
                } else {
                    self.set_volume(self.get_volume_1());
                    2
                }
            },
            Volume::Level2 => {
                match index {
                    1 => {
                        self.set_volume(self.get_volume_1());
                        1
                    },
                    2  => {
                        self.set_volume(self.get_volume_2());
                        3
                    },
                    _ => {
                        self.set_volume(0);
                        0
                    }
                }
            },
            Volume::Level3 =>  match index {
                1 => {
                    self.set_volume(self.get_volume_1());
                    1
                }
                2 => {
                    self.set_volume(self.get_volume_2());
                    2
                }
                3  => {
                    self.set_volume(self.get_volume_3());
                    3
                }
                _ => {
                    self.set_volume(0);
                    0
                }
            },
            _ => -1,
        }
        
    }

    pub fn volume_index(&mut self) -> usize {
        let volume = self.data.read().volume;
        match self.get_volume_level() {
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


}


/* SIGNAL */
pub enum SignalTypes {
    Slider(Signal<SliderData>),
    Icon(Signal<IconData>),
    Text(Signal<String>)
}

impl PlayerInfo {
    pub fn add_signal(&mut self, element: String, signal: SignalTypes) {
        self.data.write().elements.insert(element, signal);
    }
}

/* DATA GETTERS */
impl PlayerInfo {
    pub fn track(&self) -> Option<Thing> {
        self.data.read().track.clone()
    }

    pub fn has_lyrics(&self) -> bool {
        self.data.read().has_lyrics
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

    pub fn is_liked(&mut self) -> bool {
        self.data.read().is_liked
    }
}

/* PLAYLIST */
impl PlayerInfo {

    pub async fn toggle_liked(&mut self) -> bool {
        let data = self.data.read().track.clone();
        if let Some(track) = data {
            if self.is_liked() {
                match DB::remove_from_liked(track).await {
                    Ok(_) => {
                        self.data.write().is_liked = false;
                        return false
                    },
                    Err(_) => return true,
                }
            }else {
                match DB::add_to_liked(track).await {
                    Ok(_) => {
                        self.data.write().is_liked = true;
                        return true
                    },
                    Err(_) => return false,
                }
            }
        }
        false
    }

    pub async fn add_to_playlist(&mut self, playlist: Option<Thing> ) {

    }

}
/* CONTROLS */

impl PlayerInfo {

    pub async fn add_history(&mut self) {
        let some_track = self.data.read().track.clone();
        if let Some(track) = some_track {
            let _ = dbg!(DB::add_history(track).await);
            self.data.write().history_offset = 0;

        }
    }

    pub fn seek(&self, value: i64) {
        let sink = AUDIO_STREAM.write().unwrap();
        let _ = sink.try_seek(Duration::from_millis(value as u64));
    }

   
    pub fn set_repeating(&mut self, repeating: Repeating) {
        self.data.write().repeating = repeating;
    }
    pub fn toggle_shuffle(&mut self) {
        self.data.write().shuffle = !self.is_shuffle();
    }


    pub fn play_pause(&mut self) {
        let sink = AUDIO_STREAM.write().unwrap();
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
            let track = DB::get_track(song.clone()).await;
            match track {
                Ok(track_option) => { 
                if let Some(track) = track_option {
                    if let (Some(path), Some(duration), Some(title)) = (track.path, track.duration, track.title) {
                        match File::open(path) {
                            Ok(file) => {
                                match Decoder::new(BufReader::new(file)) {
                                    Ok(source) => {
                                        self.data.write().track = Some(song.clone());

                                        let sink = AUDIO_STREAM.write().unwrap();
                                        sink.clear();

                                        sink.append(source.repeat_infinite());
                                  
                                        let mut info = use_player_info();
                                        info.set(duration as i64, title, track.album, track.artist, track.album_id, track.artist_id);
                    
                                        self.data.write().is_playing = true;
                                        sink.play();
                                        self.data.write().is_liked = track.liked;

                                        if let Some(signal) = self.data.write().elements.get_mut("LIKE"){
                                            if let SignalTypes::Icon(like) = signal {
                                                like.write().set(track.liked as usize);
                                            }
                                        }

                                        if let Some(signal) = self.data.write().elements.get_mut("PLAY"){
                                            if let SignalTypes::Icon(play) = signal {
                                                play.write().set(1);
                                            }
                                        }
                                        

                                    },
                                    Err(err) => {dbg!(err);},
                                }
                            },
                            Err(err) => {dbg!(err);},
                        }
                    
                    }
                    
                    
                }},
                Err(_) => {},
            } 
        }
    }


    async fn next(&mut self, song: Option<Thing>) {
        if let Some(song) = song {
            let track = DB::get_track(song.clone()).await;
            match track {
                Ok(track_option) => { 
                if let Some(track) = track_option {
                    if let (Some(path), Some(duration), Some(title)) = (track.path, track.duration, track.title) {
                        match File::open(path) {
                            Ok(file) => {
                                match Decoder::new(BufReader::new(file)) {
                                    Ok(source) => {
                                        self.data.write().track = Some(song.clone());

                                        let sink = AUDIO_STREAM.write().unwrap();

                                        sink.append(source.repeat_infinite());
                                  
                                        let mut info = use_player_info();
                                        info.set(duration as i64, title, track.album, track.artist, track.album_id, track.artist_id);
                    
                                        self.data.write().is_playing = true;
                                        sink.play();
                                        self.data.write().is_liked = track.liked;

                                        if let Some(signal) = self.data.write().elements.get_mut("LIKE"){
                                            if let SignalTypes::Icon(like) = signal {
                                                like.write().set(track.liked as usize);
                                            }
                                        }

                                        if let Some(signal) = self.data.write().elements.get_mut("PLAY"){
                                            if let SignalTypes::Icon(play) = signal {
                                                play.write().set(1);
                                            }
                                        }
                                        

                                    },
                                    Err(err) => {dbg!(err);},
                                }
                            },
                            Err(err) => {dbg!(err);},
                        }
                    
                    }
                    
                    
                }},
                Err(_) => {},
            } 
        }
    }




    pub async fn on_track_end(&mut self) {
        match self.is_repeating() {
            Repeating::Yes => {
                self.next_song().await;
            },
            Repeating::No => {
                self.stop().await;
            },
            Repeating::One => {},
        }
    }

    pub async fn stop(&mut self) {
        let sink = AUDIO_STREAM.write().unwrap();
        self.data.write().is_playing = false;
        sink.pause(); 
    }

    pub async fn prev_song(&mut self) {
        let offset = self.data.read().history_offset;
        let result = dbg!(DB::get_history_offset(offset).await);
        match result {
            Ok(value) => {
                self.play_selected_song(value).await;
                self.data.write().history_offset += 1;
            },
            Err(_) => todo!(),
        }
    }

    pub async fn next_song(&mut self) {
        let queue_size = 10;
        let queue = self.data.write().queue.pop_front();
        let playlist = self.data.read().playlist.clone();
        match queue {
            Some(value) => {
                self.play_selected_song(Some(value)).await;
                while self.data.read().queue.len() < queue_size {   
                    self.add_random_track(&playlist).await;
                }
            },
            None => {
                self.add_random_track(&playlist).await;
               
                let queue = self.data.write().queue.pop_front();
                if let Some(value) = queue{
                    self.play_selected_song(Some(value)).await;
                }

                while self.data.read().queue.len() < queue_size {   
                    self.add_random_track(&playlist).await;
                }
            },
        };  
           
    }

    async fn add_random_track(&mut self, playlist: &Option<Thing>) -> bool{
        let result = DB::get_track_random(playlist.clone()).await;
        match result { 
            Ok(Some(value)) => {self.data.write().queue.push_back(value); return true; },
            Ok(None) => { dbg!("None"); }
            Err(err) => {dbg!(err);  },
        }
        false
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
