use dioxus::prelude::*;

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

pub fn ICON_ARTIST() -> Element {
    icon_button (
        "ARTIST".to_string(),
        ICON_SRC_ARTIST.to_string(),
        None::<fn(Event<MouseData>)>
    )
}

pub fn ICON_LIKE() -> Element {  
    changing_icon_button (
        "LIKE".to_string(),
        vec![ICON_SRC_LIKE_0.to_string(), ICON_SRC_LIKE_1.to_string()], 
        None::<fn(Event<MouseData>)>
    )
}

pub fn ICON_LYRICS() -> Element {
    icon_button (
        "LYRICS".to_string(),
        ICON_SRC_LYRICS.to_string(),
        None::<fn(Event<MouseData>)>
    )
}

pub fn ICON_SING_LYRICS() -> Element {
    icon_button (
        "SLYRICS".to_string(),
        ICON_SRC_LYRICS_SING.to_string(),
        None::<fn(Event<MouseData>)>
    )
}

pub fn ICON_NEXT() -> Element {
    icon_button (
        "NEXT".to_string(),
        ICON_SRC_NEXT.to_string(),
        None::<fn(Event<MouseData>)>
    )
}

pub fn ICON_PLAY_PAUSE() -> Element {
    changing_icon_button(
        "PLAY".to_string(),
        vec![ICON_SRC_PLAY.to_string(), ICON_SRC_PAUSE.to_string()], 
        None::<fn(Event<MouseData>)>
    )
}
pub fn ICON_PLAYLIST_ADD() -> Element {
    icon_button (
        "PLAYLIST_ADD".to_string(),
        ICON_SRC_PLAYLIST_ADD.to_string(),
        None::<fn(Event<MouseData>)>
    )
}
pub fn ICON_PLAYLIST_REMOVE() -> Element {
    icon_button ( 
        "PLAYLIST_REMOVE".to_string(),
        ICON_SRC_PLAYLIST_REMOVE.to_string(),
        None::<fn(Event<MouseData>)>
    )
}

pub fn ICON_POPUP() -> Element {
    icon_button (
        "POPUP".to_string(),
        ICON_SRC_POPUP.to_string(),
        None::<fn(Event<MouseData>)>
    )
}

pub fn ICON_PREVIOUS() -> Element {
    icon_button (
        "PREV".to_string(),
        ICON_SRC_PREVIOUS.to_string(),
        None::<fn(Event<MouseData>)>
    )
}

pub fn ICON_REMOVE() -> Element {
    icon_button (
        "REMOVE".to_string(),
        ICON_SRC_REMOVE.to_string(),
        None::<fn(Event<MouseData>)>
    )
}

pub fn ICON_REPEAT() -> Element {
    changing_icon_button(
        "REPEAT".to_string(),
        vec![ICON_SRC_REPEAT_0.to_string(), ICON_SRC_REPEAT_1.to_string(), ICON_SRC_REPEAT_2.to_string()], 
        None::<fn(Event<MouseData>)>
    )
}

pub fn ICON_SEARCH() -> Element {
    icon_button (
        "SEARCH".to_string(),
        ICON_SRC_SEARCH.to_string(),
        None::<fn(Event<MouseData>)>
    )
}

pub fn ICON_SHUFFLE() -> Element {
    changing_icon_button(
        "SHUFFLE".to_string(),
        vec![ICON_SRC_SHUFFLE_0.to_string(), ICON_SRC_SHUFFLE_1.to_string()], 
        None::<fn(Event<MouseData>)>
    )
}

pub fn ICON_VOLUME() -> Element {
    
    changing_icon_button(
        "VOLUME".to_string(),
        vec![ICON_SRC_VOLUME_0.to_string(), ICON_SRC_VOLUME_1.to_string(), ICON_SRC_VOLUME_2.to_string(), ICON_SRC_VOLUME_3.to_string()], 
        None::<fn(Event<MouseData>)>
    )
}

pub fn icon_button<F>(area: String, icon: String, function: Option<F>) -> Element
where
    F: Fn(Event<MouseData>) + 'static,
{
    rsx! {
        img {
            class: "{area}",
            style: "grid-area: {area};",
            src: "{icon}",
            onclick: move |event| {
                if let Some(f) = &function {
                    f(event);
                }
            },
        }
    }
}

pub fn changing_icon_button<F>(area: String, icons: Vec<String>, function: Option<F>) -> Element
where
    F: Fn(Event<MouseData>) + 'static,
{
    let mut icon = use_signal(|| icon_data::new(0, icons));
    
    rsx! {
        img {  
            class: "{area}",
            style: "grid-area: {area};",
            src: "{icon.read().current}",
            onclick: move |event| {
                icon.write().next();
                if let Some(f) = &function {
                    f(event);
                }
            },
        }
    }
}

struct icon_data {
    index: usize,
    current: String,
    icons: Vec<String>
}

impl icon_data {
    fn new(default: usize, icons: Vec<String>) -> Self {
        Self{index: default, current: icons[default].clone(), icons: icons}
    }
    
    fn next(&mut self) {
        self.index = (self.index+1) % self.icons.len();
        self.current = self.icons[self.index].clone();
    }
}