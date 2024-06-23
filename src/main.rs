#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod db;
mod routes;
mod gui;
mod settings;

use routes::routes::Route;
use db::handlers;
use db::database as DB;
use dioxus::prelude::*;
use dioxus_sdk::{i18n::*};

fn main() {
    LaunchBuilder::desktop().launch(app)
}

fn app() -> Element {
    use_init_i18n("en".parse().unwrap(), "en".parse().unwrap(), || {
        handlers::get_localization().expect(
            "Error getting localization, make sure the folder 'assets/localization' is redable",
        )
    });
    

    rsx! {
        link {rel: "stylesheet", href: "assets/fonts/font.css" }
        link {rel: "stylesheet", href:  "assets/themes/builtin.css" }
        button { 
            style: "position: fixed; left: 5px; top: 5px;",
            onclick: move |_| async move {
                DB::export().await;
            },
            "export DB",
         }
        Router::<Route> { }
    }
}
