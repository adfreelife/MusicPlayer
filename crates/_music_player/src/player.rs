use std::{borrow::Borrow, io::Split};

use dioxus::prelude::*;
use crate::icons;

const element_str: &str = "info SONG_NAME ARTIST ALBUM\n
lyrics LYRICS\n
controls LIKE SHUFFLE PREVIOUS PLAY NEXT REPEAT PLAYLIST_ADD VOLUME POPUP\n
duration PROGRESS CURRENT END";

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

fn parse_lines() -> impl Iterator<Item = (&'static str, impl Iterator<Item = &'static str>)> {
    element_str.lines()
        .filter_map(|line| {
            let mut parts = line.trim().split_whitespace();
            if let Some(key) = parts.next() {
                Some((key, parts))
            } else {
                None
            }
        })
}

pub fn Player() -> Element {
    rsx!{
    div{
        class: "player",
        for (id, row) in parse_lines(){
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