use dioxus::prelude::*;

use crate::{db::database as DB, gui::loading::loading, routes::routes::Route};

use super::error::RouteError;

#[component]
pub fn Loading() -> Element {
    let navigator = use_navigator();

    //Route::SomeError { err: () }

    use_future(move || async move {
        if let Err(err) = DB::init().await {
            navigator.replace(Route::SomeError{
                err: ("on_start - db init", err.to_string().as_str()).into()
            });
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
                navigator.replace(Route::SomeError{ 
                    err: ("on_start - storage", err.to_string().as_str()).into()
                });
            }
        }
    });

    loading()
}