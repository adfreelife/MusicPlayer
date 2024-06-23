use dioxus::prelude::*;
use dioxus_sdk::{i18n::*, translate};

use crate::{db::database as DB, gui::loading::loading, routes::routes::Route};

#[component]
pub fn Loading() -> Element {
    let navigator = use_navigator();

    use_future(move || async move {
        if let Err(err) = DB::init().await {
            navigator.replace(Route::SomeError{ what: "on_start - db init".to_string(), err: err.to_string()});
        }
        let storage = DB::get_storage().await;
        match storage {
            Ok(arr) => {
                if arr.len() > 0 {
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