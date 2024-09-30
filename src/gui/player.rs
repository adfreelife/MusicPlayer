
use std::time::Duration;

use dioxus::prelude::*;
use crate::{gui::{gui_elements::{use_gui, SliderData}, icons}, settings::{self, use_player}};


#[component]
fn match_element(element: String) -> Element {
    match element.as_str() {
        
        "SONG_NAME" => {
            let mut gui = use_gui();
            gui.add_element("SONG_NAME".to_string(), use_signal(|| "".to_string()).into());
            
            rsx!{ span{ class: "SONG_NAME", style: "grid-area: SONG_NAME;", {gui.get_text("SONG_NAME".to_string())} } }
        },
        "ARTIST" => {
            let mut gui = use_gui();
            gui.add_element("ARTIST".to_string(), use_signal(|| "".to_string()).into());
            rsx!{ span{ 
                class: "ARTIST", 
                style: "grid-area: ARTIST;", 
                onclick: move |_| async move {
                    gui.execute_all("ARTIST".to_string()).await;
                },
                {gui.get_text("ARTIST".to_string())}} }
        },
        "ALBUM" => {
            let mut gui = use_gui();
            gui.add_element("ALBUM".to_string(), use_signal(|| "".to_string()).into());
            rsx!{ span{ 
                class: "ALBUM", 
                style: "grid-area: ALBUM;",
                onclick: move |_| async move {
                    gui.execute_all("ALBUM".to_string()).await;
                },
                {gui.get_text("ALBUM".to_string())} } }
        },
        "LYRICS" => {
            let mut gui = use_gui();
            gui.add_element("LYRICS".to_string(), use_signal(|| true).into());
            rsx! {
                if gui.get_bool("LYRICS".to_string()) {
                    {icons::ICON_LYRICS()}
                }
            }
        },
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
            let mut gui = use_gui();    
            let mut player = use_player();    
            gui.add_element("PROGRESS".to_string(), use_signal(|| SliderData::new()).into());

            use_future(move || async move {
                loop {
                    
                    if player.is_playing() {
                        if !gui.slider_increase("PROGRESS".to_string()) {
                            player.song_end().await;
                    }}
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
            });
            rsx!{ input { 
                class: "PROGRESS", 
                style: "grid-area: PROGRESS; width: 100%;", 
                r#type: "range", 
                min: 0, 
                max: gui.get_slider_max("PROGRESS".to_string()), 
                value: gui.get_slider("PROGRESS".to_string()),
                oninput: move |e| async move {
                    gui.execute_all_value("PROGRESS".to_string(), e.value()).await
                }
            } }
        },
        "CURRENT" => {
            let mut gui = use_gui();        
            gui.add_element("PROGRESS".to_string(), use_signal(|| SliderData::new()).into());
            rsx!{ span{ class: "CURRENT", style: "grid-area: CURRENT;", {gui.get_slider_str("PROGRESS".to_string())} } }
        },
        "END" => {
            let mut gui = use_gui();        
            gui.add_element("PROGRESS".to_string(), use_signal(|| SliderData::new()).into());
            rsx!{ span{ class: "END", style: "grid-area: END;", {gui.get_slider_max_str("PROGRESS".to_string())} } }
        },
        "VLINE" => rsx!{ span{ style: "border: 1px solid black"}},
        "HLINE" => rsx!{ hr {}},
        _ => rsx!{"? {element}"}
    }
}



pub fn Player() -> Element {

    rsx!{
        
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