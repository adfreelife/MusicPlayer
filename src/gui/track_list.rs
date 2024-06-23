use std::{borrow::Borrow, time::Duration};

use dioxus::prelude::*;
use dioxus_sdk::{i18n::*, translate};
use global_attributes::max_lines;
use crate::{
    db::{database as DB, models::Track},
    gui::icons, routes::routes::Route
};

use super::loading::loading;


#[derive(Clone, PartialEq, Copy)]
pub struct Current_Track {
    pub selected: Signal<Track>,
}

pub fn get_current_track() -> Current_Track {
    use_hook(|| {
        let selected = consume_context::<Signal<Track>>();

        Current_Track {
            selected,
        }
    })
}

#[component]
pub fn track_list() -> Element {
    let navigator = use_navigator();
    let mut i18 = use_i18();
    //let mut current_track = get_current_track();

    let offset: Signal<usize> = use_signal(|| 0);
    // calculate this based on screen-size
    let limit: Signal<usize> = use_signal(|| 20);
    let mut tracks_count: Signal<usize> = use_signal(|| 0);
    
    use_future(move || async move { match DB::get_all_tracks().await {
        Ok(value) => {
            tracks_count.set(value);
        },
        Err(err) => {
            navigator.replace(Route::SomeError{ what: "track_list - get all tracks".to_string(), err: err.to_string()});
        },
    }}); 

    let mut resources = use_resource(move || async move {
        match DB::get_tracks(offset(), limit()).await {
            Ok(output) => {
/* 
                if output.len() > 0 || offset() > 0 {
                    output
                }else {
                    tokio::time::sleep(Duration::from_secs(5)).await;
                    match DB::get_tracks(offset(), limit()).await {
                        Ok(retry_output) => retry_output,
                        Err(err) => {
                            navigator.replace(Route::SomeError { what: "track_list - get tracks retry".to_string(),  err: err.to_string() });
                            Vec::new()
                        },
                    }
                }*/
                ()
            },
            Err(err) => {
                navigator.replace(Route::SomeError{ what: "track_list - get tracks".to_string(), err: err.to_string()});
                //Vec::new()
                ()
            },
        }

    });

    match &*resources.read_unchecked() {
        None=>loading(),
        Some(tracks) => {
            rsx! { 
                "Songs: {tracks_count}"
                div {
                    class: "PLAYLIST"
                }
                /*for track in tracks {
                    div {
                        onclick: move |_| {

                        },
                        "{track.path}"
                    }
                }*/
            }
        }, 
    }
}