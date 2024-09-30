use dioxus::prelude::*;

use crate::{db, gui::{self, gui_elements::use_gui, player, track_list}, settings::use_player};

#[component]
pub fn Home() -> Element {
    let mut gui = use_gui();
    
    rsx! {
        if gui.get_bool("LYRICS".to_string()) {
            div {
                class: "lyrics",
                "LYRICS"
            }
        }
        div {
            class: "playlist",
            track_list::track_list {  }
        }
        
        player::Player{}
      }
}