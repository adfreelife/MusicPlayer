use crate::gui::change_language::change_language;

use dioxus::prelude::*;


#[component]
pub fn Settings() -> Element {
    rsx!{
        change_language{}
    }
}