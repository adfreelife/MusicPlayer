use std::time::Duration;

use crate::{
    gui::{gui_elements::SliderData, icons},
    settings::{self, use_player, Repeating, SignalTypes},
};
use dioxus::prelude::*;
use surrealdb::sql::Thing;

struct PlayerInfoData {
    slider: SliderData,
    name: String,
    running: i64,
    artist: Option<String>,
    album: Option<String>,
    artist_id: Option<Thing>,
    album_id: Option<Thing>,
    once: bool,
}

impl PlayerInfoData {
    fn new() -> Self {
        Self {
            slider: SliderData::new(),
            name: "unknown".to_string(),
            album: None,
            artist: None,
            album_id: None,
            artist_id: None,
            running: 0,
            once: true,
        }
    }
}

add_context!(PlayerInfoData::new());

use_context!(use_player_info, PlayerInfo, {data: Signal<PlayerInfoData>});

impl PlayerInfo {
    pub fn set(&mut self, value: i64, name: String, album: Option<String>, artist: Option<String>, album_id: Option<Thing>, artist_id: Option<Thing>) {
        let mut data = self.data.write();
        data.slider.set(value);
        data.name = name;
        data.artist = artist;
        data.album = album;
        data.album_id = album_id;
        data.artist_id = artist_id;
        data.running = 0;
        data.once = true;
    }

    pub fn set_value(&mut self, value: i64) {
        self.data.write().slider.set_value(value);
    }

    pub fn increase(&mut self) -> bool {
        self.data.write().running += 100;
        self.data.write().slider.increase()
    }

    pub fn once(&mut self) -> bool {
        let once = self.data.read().once;
        self.data.write().once = false;
        once
    }

    pub fn ratio(&mut self) -> f64 {
        let data = self.data.read();
        data.running as f64 / data.slider.max() as f64
    }

    pub fn get_max(&self) -> i64 {
        self.data.read().slider.max()
    }

    pub fn get_value(&self) -> i64 {
        self.data.read().slider.value()
    }

    pub fn get_max_str(&self) -> String {
        self.data.read().slider.max_str()
    }

    pub fn get_value_str(&self) -> String {
        self.data.read().slider.value_str()
    }
    
    pub fn get_name(&self) -> String {
        self.data.read().name.clone()
    }

    pub fn get_album(&self) -> String {
        self.data.read().album.clone().unwrap_or("unknown".to_string())
    }

    pub fn get_artist(&self) -> String {
        self.data.read().artist.clone().unwrap_or("unknown".to_string())
    }

    pub fn get_album_id(&self) -> Option<Thing> {
        self.data.read().album_id.clone()
    }

    pub fn get_artist_id(&self) -> Option<Thing> {
        self.data.read().artist_id.clone()
    }
}

#[component]
fn match_element(element: String) -> Element {
    match element.as_str() {
        "SONG_NAME" => {
            let mut info = use_player_info();
            rsx! { span{ class: "SONG_NAME", style: "grid-area: SONG_NAME;", {info.get_name()} } }
        }
        "ARTIST" => {
            let mut info = use_player_info();
            rsx! { 
                span{
                    class: "ARTIST",
                    style: "grid-area: ARTIST;",
                    onclick: move |_| async move {
                        info.get_artist_id();
                    },
                    {info.get_artist()}
        }}}
        "ALBUM" => {
            let mut info = use_player_info();
            rsx! { span{
            class: "ALBUM",
            style: "grid-area: ALBUM;",
            onclick: move |_| async move {
                info.get_album_id();
            },
            {info.get_album()} 
        }}}
        "LYRICS" => {
            let mut player = use_player();
            rsx! {
                if player.has_lyrics() {
                    {icons::ICON_LYRICS()}
                }
            }
        }
        "LIKE" => icons::ICON_LIKE(),
        "SHUFFLE" => icons::ICON_SHUFFLE(),
        "PREVIOUS" => icons::ICON_PREVIOUS(),
        "PLAY" => icons::ICON_PLAY_PAUSE(),
        "NEXT" => icons::ICON_NEXT(),
        "REPEAT" => icons::ICON_REPEAT(),
        "PLAYLIST_ADD" => icons::ICON_PLAYLIST_ADD(),
        "VOLUME" => icons::ICON_VOLUME(),
        "POPUP" => icons::ICON_POPUP(),
        "PROGRESS" => {
            let mut player = use_player();

            let mut info = use_player_info();

            use_future(move || async move {
                loop {
                    if player.is_playing() {
                        if !info.increase() {
                            player.on_track_end().await;
                        }else {
                            if info.ratio() > player.get_history_ratio() && info.once() {
                                player.add_history().await;
                            }
                        }
                        
                    }

                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
            });
            rsx! { input {
                class: "PROGRESS",
                style: "grid-area: PROGRESS; width: 100%;",
                r#type: "range",
                min: 0,
                max: info.get_max(),
                value: info.get_value(),
                oninput: move |e| async move {
                    let value = e.value().parse().unwrap_or(0);
                    info.set_value(value);
                    player.seek(value)
                }
            } }
        }
        "CURRENT" => {
            let mut info = use_player_info();
            rsx! { span{ class: "CURRENT", style: "grid-area: CURRENT;", {info.get_value_str()} } }
        }
        "END" => {
            let mut info = use_player_info();
            rsx! { span{ class: "END", style: "grid-area: END;", {info.get_max_str()} } }
        }
        "VLINE" => rsx! { span{ class:"VLINE", style: "grid-area: VLINE;border: 1px solid black"}},
        "HLINE" => rsx! { hr { class:"HLINE", style: "grid-area: HLINE" }},
        _ => rsx! {"? {element}"},
    }
}

pub fn Player() -> Element {
    let slider = (|| SliderData::new());

    rsx! {

    div{
        class: "player",
        for (id, row) in settings::get_player(){
            div {
                class: "{id}",
                style: "grid-area: {id}",
                for el in row {
                    match_element{element: el}
                }
            }
        }
    }
    }
}
