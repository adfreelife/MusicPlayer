
use dioxus::prelude::*;
use crate::{gui::icons, settings};


#[component]
fn match_element(element: String) -> Element {
    match element.as_str() {
        "SONG_NAME" => rsx!{ span{ class: "SONG_NAME", style: "grid-area: SONG_NAME;" } },
        "ARTIST" => rsx!{ span{ class: "ARTIST", style: "grid-area: ARTIST;" } },
        "ALBUM" => rsx!{ span{ class: "ALBUM", style: "grid-area: ALBUM;" } },
        "LYRICS" => icons::ICON_LYRICS(),
        "LIKE" => icons::ICON_LIKE(),
        "SHUFFLE" => icons::ICON_SHUFFLE(),
        "PREVIOUS" => icons::ICON_PREVIOUS(),
        "PLAY" => icons::ICON_PLAY_PAUSE(),
        "NEXT" => icons::ICON_NEXT(),
        "REPEAT" => icons::ICON_REPEAT(),
        "PLAYLIST_ADD" => icons::ICON_PLAYLIST_ADD(),
        "VOLUME" => icons::ICON_VOLUME(),
        "POPUP" => icons::ICON_POPUP(),
        "PROGRESS" => rsx!{ input { class: "PROGRESS", style: "grid-area: PROGRESS; width: 100%;", r#type: "range", min: 0, max: 362439 } },
        "CURRENT" => rsx!{ span{ class: "CURRENT", style: "grid-area: CURRENT;", "--:--:--" } },
        "END" => rsx!{ span{ class: "END", style: "grid-area: END;", "--:--:--" } },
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