use dioxus::prelude::*;
use dioxus_sdk::{i18n::*, translate};

use crate::{
    db::{database as DB, handlers, models::Storage},
    routes::routes::Route,
    gui::change_language::change_language
};

#[component]
pub fn FirstSetup() -> Element {
    let navigator = use_navigator();
    let mut paths = use_signal(|| {
        let default = handlers::get_default_path();
        if let Some(path) = default {
            vec![Storage::new(&path)]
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
                             if path.is_excluded { "Excluded: " }
                             span {
                                class: "truncate-start",
                                "{path.path}",
                             }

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
                                    for folder in folders {
                                        if paths.iter().any(|p| &p.path.to_owned() == &folder) {
                                            // notify user that they added the same folder
                                        }else if let Some(index) = paths.iter().position(|p| folder.starts_with(&p.path.to_owned())) {
                                            paths.insert(index+1, Storage::excluded(&folder));
                                        } else if paths.iter().any(|p| p.path.starts_with(&folder)) {
                                            // notify user that they added parent folder
                                        }else{
                                            paths.push(Storage::new(&folder));
                                        }
                                    }
                        }}}
                    }
                    button {
                        class: "button",
                        onclick: move |_| async move {
                            if paths.len() > 0 {
                                DB::add_bulk_storage(paths()).await;
                                DB::import_all().await;
                                navigator.replace(Route::Home);
                            } else {
                                // notify user that no path was added yet
                            }
                        },
                        {translate!(i18, "next")}

                    }
                }

            }
        }
    }
}



