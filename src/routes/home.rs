use dioxus::prelude::*;
use dioxus_sdk::{i18n::*, translate};

use crate::gui::{player, track_list};

#[component]
pub fn Home() -> Element {
    
    rsx! {
        div {
            class: "lyrics",
            "LYRICS"
        }
        div {
            class: "playlist",
            track_list::track_list {  }
        }
        
        player::Player{}
      }
}