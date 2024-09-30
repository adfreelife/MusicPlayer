
use dioxus::prelude::*;

use super::gui_elements::{use_gui, IconData, GuiTypes};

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
    ($function:ident, $area:expr, $icon_start:expr, $icons:expr) => {
        pub fn $function() -> Element {
            let mut gui = use_gui();

            gui.add_element(
                $area.to_string(),
                use_signal(|| IconData::new($icon_start, $icons)).into(),
            );

            rsx! {
                img {
                    class: $area,
                    style: format!("grid-area: {}", $area),
                    src: gui.get_icon($area.to_string()),
                    onclick: move |_| async move {
                        gui.next_icon($area.to_string());
                        gui.execute_all($area.to_string()).await;
                    },
                }
            }
        }
    };

    // Case for icon_button with a function
    ($function:ident, $area:expr, $icon:expr) => {
        pub fn $function() -> Element {
            let mut gui = use_gui();
            gui.add_element($area.to_string(), GuiTypes::None);

            rsx! {
                img {
                    class: $area,
                    style: format!("grid-area: {}", $area),
                    src: $icon,
                    onclick: move |_| async move {
                        gui.execute_all($area.to_string()).await;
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

icon_button!(ICON_ARTIST, "ARTIST", ICON_SRC_ARTIST);

icon_button!(
    ICON_LIKE,
    "LIKE",
    0,
    icons!(ICON_SRC_LIKE_0, ICON_SRC_LIKE_1)
);

icon_button!(
    ICON_LYRICS, 
    "ICON_LYRICS",
    0,
    icons!(ICON_SRC_LYRICS, ICON_SRC_LYRICS_SING)
);


icon_button!(ICON_NEXT, "NEXT", ICON_SRC_NEXT);

icon_button!(
    ICON_PLAY_PAUSE,
    "PLAY",
    0,
    icons!(ICON_SRC_PLAY, ICON_SRC_PAUSE)
);

icon_button!(ICON_PLAYLIST_ADD, "PLAYLIST_ADD", ICON_SRC_PLAYLIST_ADD);

icon_button!(
    ICON_PLAYLIST_REMOVE,
    "PLAYLIST_REMOVE",
    ICON_SRC_PLAYLIST_REMOVE
);

icon_button!(ICON_POPUP, "POPUP", ICON_SRC_POPUP);

icon_button!(ICON_PREVIOUS, "PREV", ICON_SRC_PREVIOUS);

icon_button!(ICON_REMOVE, "REMOVE", ICON_SRC_REMOVE);

icon_button!(
    ICON_REPEAT,
    "REPEAT",
    0,
    icons!(ICON_SRC_REPEAT_0, ICON_SRC_REPEAT_1, ICON_SRC_REPEAT_2)
);

icon_button!(ICON_SEARCH, "SEARCH", ICON_SRC_SEARCH);

icon_button!(
    ICON_SHUFFLE,
    "SHUFFLE",
    0,
    icons!(ICON_SRC_SHUFFLE_0, ICON_SRC_SHUFFLE_1)
);

icon_button!(
    ICON_VOLUME,
    "VOLUME",
    0,
    icons!(
        ICON_SRC_VOLUME_0,
        ICON_SRC_VOLUME_1,
        ICON_SRC_VOLUME_2,
        ICON_SRC_VOLUME_3
    )
);
