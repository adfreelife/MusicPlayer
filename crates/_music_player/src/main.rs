#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod icons;
mod player;

use dioxus::prelude::*;
use dioxus_sdk::{i18n::*, translate};

use database as DB;

fn main() {
    LaunchBuilder::desktop().launch(app)
}

#[component]
fn change_language() -> Element {
    
    rsx! {
        select {
            oninput: move |ev| {
                change_language_i18(ev.value().parse().unwrap())
            },
            {(language_list_i18().iter()).map(|(id, name)| {
                rsx! { option { value: id.to_string(), "{name}" }}
            })}
        }
    }
}

#[component]
fn FirstSetup() -> Element {
    let navigator = use_navigator();
    let mut paths = use_signal(|| {
        let default = io_handlers::get_default_path();
        if let Some(path) = default {
            vec![path]
        } else {
            Vec::new()
        }
    });

    let i18 = use_i18();
    
    rsx! {
        div {
            style: "position: fixed; top: 10px; left: 10px;",
            change_language {}
        }
        div {
            class: "flex center first_try",
            div {
                class: "first_try_box",
                span {
                    class: "xlarge bold",
                    {translate!(i18, "choose_folder")}
                }

                div {
                    class: "first_try_box_list",
                    {(paths.iter().enumerate()).map(|(index, path)| rsx!{
                        div {
                            class: "flex hcenter",
                            button {
                                class: "button-remove small",
                                onclick: move |_| {
                                    let i: usize = index;
                                    paths.remove(i);
                                },
                                
                             }
                            "{path}",

                        }
                    })}
                }
                div {
                    class: "flex first_try_next",
                    label {
                        class: "button",
                        {translate!(i18, "add_folder")}
                        input {
                            style: "display: none",
                            name: "file-upload",
                            r#type: "file",
                            directory: true,
                            multiple: true,
                            onchange: move |evt| {
                                if let Some(file_engine) = evt.files() {
                                    let folders = file_engine.files();
                                    paths.extend(folders);
                                    
                        }}}
                    }
                    button {
                        class: "button",
                        onclick: move |_| async move {
                            for path in paths.iter() {
                                let _ = DB::add_storage(dbg!(path.to_string())).await;
                            }
                            navigator.replace(Route::Home);
                        },
                        {translate!(i18, "next")}
                        
                    }
                }

            }
        }
    }
}

#[component]
fn Settings() -> Element {
    rsx!{
        change_language{}
    }
}




#[component]
fn Home() -> Element {
    rsx! {
        div {
            class: "lyrics",
            "LYRICS"
        }
        div {
            class: "playlist",
            "PLAYLIST"
        }
        player::Player{}
      }
}

#[component]
fn SomeError(err: String) -> Element {
    rsx!{div{ "Error ... {err}" }}
}

#[component]
fn Loading() -> Element {
    let navigator = use_navigator();

    use_future(move || async move {
        let storage = DB::get_storage().await;
        match storage {
            Ok(arr) => {
                if dbg!(arr.len()) > 0 {
                    navigator.replace(Route::Home);
                } else {
                    navigator.replace(Route::FirstSetup);
                }
            }
            Err(err) => {
                navigator.replace(Route::SomeError{err: err.to_string()});
            }
        }
    });

    rsx!{div{ "Loading ... " }}
}


#[derive(Routable, PartialEq, Clone, Debug)]
enum Route {
    #[route("/firstTime")]
    FirstSetup,
    #[route("/home")]
    Home,
    #[route("/error")]
    SomeError { err: String },
    #[route["/"]] 
    Loading
}



fn app() -> Element {
    use_init_i18n("en".parse().unwrap(), "en".parse().unwrap(), || {
        io_handlers::get_localization().expect(
            "Error getting localization, make sure the folder 'assets/localization' is redable",
        )
    });

    
    
    rsx! {
        link {rel: "stylesheet", href: "assets/fonts/font.css" }
        link {rel: "stylesheet", href:  "assets/themes/builtin.css" }
        Router::<Route> { }
    }
}
