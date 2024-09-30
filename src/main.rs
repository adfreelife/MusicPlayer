#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[macro_use]
mod macros;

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
    #[cfg(feature = "native")]
    dioxus_blitz::launch(app);
    #[cfg(not(feature = "native"))]
    LaunchBuilder::desktop().launch(app)
}

fn app() -> Element {
    use_init_i18n("en".parse().unwrap(), "en".into(), || {
        handlers::get_localization().expect(
            "Error getting localization, make sure the folder 'assets/localization' is redable",
        )
    });

    context_init!(settings, db, gui);
    settings::init();

    #[cfg(debug_assertions)]
    debug_menu();
    
    rsx! {
        head {
            link {rel: "stylesheet", href: "assets/fonts/font.css" }
            link {rel: "stylesheet", href:  "assets/themes/builtin.css" }
        }
        body {
            Router::<Route> { }
        }
    }
}

fn debug_menu() {
    let dom = VirtualDom::new(popup);
    dioxus::desktop::window().new_window(dom, Default::default());
}

fn popup() -> Element {
    rsx! {
        div{
            button { 
                onclick: move |_| async move {
                    DB::export().await;
                },
                "export DB",
            }
            button { 
                onclick: move |_| async move {
                    let _ = DB::reimport().await;
                },
                "Re-import",
            }
        }
    }
}
