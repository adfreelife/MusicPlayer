use dioxus::prelude::*;
use dioxus_sdk::{i18n::*, translate};

use crate::{
    db::{database as DB, handlers},
    routes::routes::Route,
    gui::change_language::change_language
};

#[component]
pub fn FirstSetup() -> Element {
    let navigator = use_navigator();
    let mut paths = use_signal(|| {
        let default = handlers::get_default_path();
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
