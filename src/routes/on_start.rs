use dioxus::prelude::*;

use crate::{db::database as DB, gui::loading::loading, routes::routes::Route};

#[component]
pub fn Loading() -> Element {
    let navigator = use_navigator();

    use_future(move || async move {
        if let Err(err) = DB::init().await {
            navigator.replace(Route::SomeError{ what: "on_start - db init".to_string(), err: err.to_string()});
        }
        match DB::has_storage_option().await {
            Ok(arr) => {
                if arr {
                    navigator.replace(Route::Home);
                } else {
                    navigator.replace(Route::FirstSetup);
                }
            }
            Err(err) => {
                navigator.replace(Route::SomeError{ what: "on_start - storage".to_string(), err: err.to_string()});
            }
        }
    });

    loading()
}