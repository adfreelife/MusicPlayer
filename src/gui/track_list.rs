
use std::time::Duration;

use dioxus::prelude::*;
use dioxus_sdk::i18n::*;
use tokio::time::sleep;
use crate::{
    db::{database as DB, models::Track_Player}, gui::gui_elements::time_str, routes::{ routes::Route}, settings
};

use super::loading::loading;


#[component]
pub fn track_list(items: Signal<Vec<Vec<Track_Player>>>) -> Element {
    
    let mut player = settings::use_player();

    rsx! {  
        
        
            {items.iter().map(|body| rsx!{
            
            tbody {
                {body.iter().map(|track| {
                    let track = track.clone();
                    let id = track.id.clone();
                    rsx!{
                        tr { 
                            onclick: move |_| {
                            let value = id.clone();
                            async move {
                                //let id = track.id.clone();
                                player.play_selected_song(value).await;
                            }
                            },
                            {settings::get_playlist().map(move |t| {
                                match t {
                                    "TITLE" => rsx!{td{{track.title.clone()}}},
                                    "ARTIST" => rsx!{td{{track.artist.clone().unwrap_or("unknown".to_string())}}},
                                    "ALBUM" => rsx!{td{{track.album.clone().unwrap_or("unknown".to_string())}}},
                                    //"RELEASE_YEAR" => rsx!{td{{track.title.clone()}}},
                                    //"GENRE" => rsx!{td{{track.title.clone()}}},
                                    "DURATION" => rsx!{td{{time_str((track.duration.unwrap_or(0) / 1000).try_into().unwrap_or(0))}}},
                                    _ => rsx!{}
                                }
                            })}
                        }
                    }
                })}
            }})
                
        }
        
    }

}