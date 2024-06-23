use crate::db;
use crate::gui::change_language::change_language;

use db::database as DB;
use db::handlers as io_handlers;
use dioxus::prelude::*;
use dioxus_sdk::{i18n::*, translate};


#[component]
pub fn Settings() -> Element {
    rsx!{
        change_language{}
    }
}