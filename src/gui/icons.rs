
use std::vec;

use dioxus::prelude::*;

use crate::settings::{self, use_player};

use super::gui_elements::{IconData};

const ICON_SRC_ARTIST: &str = "assets/icons/artist.svg";
const ICON_SRC_LIKE_0: &str = "assets/icons/like_0.svg";
const ICON_SRC_LIKE_1: &str = "assets/icons/like_1.svg";
const ICON_SRC_LYRICS: &str = "assets/icons/lyrics.svg";
const ICON_SRC_LYRICS_SING: &str = "assets/icons/lyrics_sing.svg";
const ICON_SRC_NEXT: &str = "assets/icons/next.svg";
const ICON_SRC_PAUSE: &str = "assets/icons/pause.svg";
const ICON_SRC_PLAY: &str = "assets/icons/play.svg";
const ICON_SRC_PLAYLIST_ADD: &str = "assets/icons/playlist_add.svg";
const ICON_SRC_PLAYLIST_REMOVE: &str = "assets/icons/playlist_remove.svg";
const ICON_SRC_POPUP: &str = "assets/icons/popup.svg";
const ICON_SRC_PREVIOUS: &str = "assets/icons/previous.svg";
const ICON_SRC_REMOVE: &str = "assets/icons/remove.svg";
const ICON_SRC_REPEAT_0: &str = "assets/icons/repeat_0.svg";
const ICON_SRC_REPEAT_1: &str = "assets/icons/repeat_1.svg";
const ICON_SRC_REPEAT_2: &str = "assets/icons/repeat_2.svg";
const ICON_SRC_SEARCH: &str = "assets/icons/search.svg";
const ICON_SRC_SHUFFLE_0: &str = "assets/icons/shuffle_0.svg";
const ICON_SRC_SHUFFLE_1: &str = "assets/icons/shuffle_1.svg";
const ICON_SRC_VOLUME_0: &str = "assets/icons/volume_0.svg";
const ICON_SRC_VOLUME_1: &str = "assets/icons/volume_1.svg";
const ICON_SRC_VOLUME_2: &str = "assets/icons/volume_2.svg";
const ICON_SRC_VOLUME_3: &str = "assets/icons/volume_3.svg";

macro_rules! icon_button {
        // Case for icon_button with a function
    ($function:ident, $area:literal, $icon:expr $(,player: [$player:ident])? 
     $(,$onclick:block)? $(,before: $before:block)?) => {
        pub fn $function() -> Element {

            $(let mut $player = use_player();)?

            $($before)?

            rsx! {
                img {
                    class: $area,
                    style: format!("grid-area: {}", $area),
                    src: $icon,
                    onclick: move |_| async move {
                        dbg!($area);
                        $($onclick)?
                    },
                }
            }
        }
    };

    ($function:ident, $area:literal, $icon_start:expr, $icons:expr
     $(,player: [$player:ident])? $(,index: [$index:ident])? $(,$onclick:block)? $(,before: $before:block)? ) => {
        pub fn $function() -> Element {
            $(let mut $player = use_player();)?

            let mut icons = use_signal(|| IconData::new($icon_start, $icons));

            $($before)?

            rsx! {
                img {
                    class: $area,
                    style: format!("grid-area: {}", $area),
                    src: icons.read().current(),
                    onclick: move |_| async move {
                        icons.write().next();

                        $(let $index = icons.read().current_index();)?

                        $($onclick)?
                    },
                }
            }
        }
    };

    ($function:ident, $area:literal, $icon_start:expr, $icons:expr, icons: [$icons_var:ident]  
     $(,player: [$player:ident])? $(,$onclick:block)? $(,before: $before:block)?) => {
        pub fn $function() -> Element {
            $(let mut $player = use_player();)?

            let mut $icons_var = use_signal(|| IconData::new($icon_start, $icons));

            $($before)?

            rsx! {
                img {
                    class: $area,
                    style: format!("grid-area: {}", $area),
                    src: $icons_var.read().current(),
                    onclick: move |_| async move {
                        $($onclick)?
                    },
                }
            }
        }
    };


}



macro_rules! icons {
    ( $( $icon:expr ),+ ) => {
        vec![ $( $icon.to_string() ),+ ]
    };
}

icon_button!(
    ICON_ARTIST, 
    "ARTIST", 
    ICON_SRC_ARTIST
);

icon_button!(
    ICON_LIKE,
    "LIKE",
    0,
    icons!(ICON_SRC_LIKE_0, ICON_SRC_LIKE_1),
    icons: [icons],
    player: [player],
    {
        icons.write().set(player.toggle_liked().await as usize);
        
    },
    before: {
        player.add_signal("LIKE".to_string(), settings::SignalTypes::Icon(icons));
    }
    
);

icon_button!(
    ICON_LYRICS, 
    "ICON_LYRICS",
    0,
    icons!(ICON_SRC_LYRICS, ICON_SRC_LYRICS_SING),
    icons: [icons],
    player: [player],
    before: {
        player.add_signal("ICON_LYRICS".to_string(), settings::SignalTypes::Icon(icons));
    }
);


icon_button!(
    ICON_NEXT, 
    "NEXT", 
    ICON_SRC_NEXT,
    player: [player],
    {
        player.next_song().await;
    }
);

icon_button!(
    ICON_PLAY_PAUSE,
    "PLAY",
    0,
    icons!(ICON_SRC_PLAY, ICON_SRC_PAUSE),
    icons: [icons],
    player: [player],
    {
        icons.write().next();
        player.play_pause();
    },
    before: {
        player.add_signal("PLAY".to_string(), settings::SignalTypes::Icon(icons));
    }
    
);

icon_button!(
    ICON_PLAYLIST_ADD, 
    "PLAYLIST_ADD", 
    ICON_SRC_PLAYLIST_ADD
);

icon_button!(
    ICON_PLAYLIST_REMOVE,
    "PLAYLIST_REMOVE",
    ICON_SRC_PLAYLIST_REMOVE
);

icon_button!(
    ICON_POPUP, 
    "POPUP", 
    ICON_SRC_POPUP
);

icon_button!(
    ICON_PREVIOUS, 
    "PREV", 
    ICON_SRC_PREVIOUS,
    player: [player],
    {
        player.prev_song().await;
    }
);

icon_button!(
    ICON_REMOVE, 
    "REMOVE", 
    ICON_SRC_REMOVE

);

icon_button!(
    ICON_REPEAT,
    "REPEAT",
    player.is_repeating_index(),
    icons!(ICON_SRC_REPEAT_0, ICON_SRC_REPEAT_1, ICON_SRC_REPEAT_2),
    player: [player],
    index: [index], 
    {
        match index {
            1 => player.set_repeating(crate::settings::Repeating::Yes),
            2 => player.set_repeating(crate::settings::Repeating::One),
            _ => player.set_repeating(crate::settings::Repeating::No),
        }
    }
);

icon_button!(
    ICON_SEARCH, 
    "SEARCH", 
    ICON_SRC_SEARCH
    
);

icon_button!(
    ICON_SHUFFLE,
    "SHUFFLE",
    player.is_shuffle() as usize,
    icons!(ICON_SRC_SHUFFLE_0, ICON_SRC_SHUFFLE_1),
    player: [player],
    {
        player.toggle_shuffle();
    }
);


pub fn ICON_VOLUME() -> Element {
    let mut player = use_player();

    let index = player.volume_index();

    let mut icons = use_signal(|| IconData::new( index, icons!(
        ICON_SRC_VOLUME_0,
        ICON_SRC_VOLUME_1,
        ICON_SRC_VOLUME_2,
        ICON_SRC_VOLUME_3
    )));

    let mut slider = use_signal(|| false);

    rsx! {
        img {
            class: "VOLUME",
            style: "grid-area: VOLUME",
            src: icons.read().current(),
            onclick: move |_| async move {
                let index = icons.read().current_index();
                match player.volume_change(index+1) {
                    v if v >= 0 => {
                        icons.write().set(v as usize);
                    }
                    _ => {
                        *slider.write() = true;
                    }
                }
                    
            },
        }
        if slider() {
            input { 
                class: "VOLUME_SLIDER", 
                r#type: "range",
                min: 0,
                max: 100,
                value: 50,
                onfocusout: move |e| async move {
                    icons.write().set(player.volume_index());
                    *slider.write() = false;
                },
                oninput: move |e| async move {
                    player.set_volume(e.value().parse().unwrap_or(0));
                    //gui.execute_all_value("PROGRESS".to_string(), e.value()).await
                }
            }
        }
    }
}

