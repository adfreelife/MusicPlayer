use dioxus::prelude::*;
use dioxus_sdk::{i18n::*, translate};

pub fn loading() -> Element {
    rsx!{div{ "Loading ... " }}
}