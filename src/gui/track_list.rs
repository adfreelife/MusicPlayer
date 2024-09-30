
use std::time::Duration;

use dioxus::prelude::*;
use dioxus_sdk::i18n::*;
use tokio::time::sleep;
use crate::{
    db::database as DB, routes::routes::Route, settings
};

use super::loading::loading;



#[component]
pub fn track_list() -> Element {
    let navigator = use_navigator();
    let _i18 = use_i18();
    let mut tasks = DB::get_bg_tasks();
    let mut player = settings::use_player();

    let offset: Signal<usize> = use_signal(|| 0);
    // calculate this based on screen-size
    let limit: Signal<usize> = use_signal(|| 20);
    //let mut tracks_count: Signal<usize> = use_signal(|| 0);
    //let mut tracks_index_time: Signal<String> = use_signal(|| "0".to_owned() );
    
    /*use_future(move || async move { 
        
        while tasks.check_all_finished().await > 0 {

            sleep(Duration::from_secs(5)).await;
        }
        let elapsed = start.elapsed();
        tracks_index_time.set(format!("{:?}", elapsed));
        match DB::count_tracks().await {
            Ok(amount) => {
                tracks_count.set(amount);
            },
            Err(err) => {
                navigator.replace(Route::SomeError{ what: "track_list - get all tracks".to_string(), err: err.to_string()});
            }
        
    }}); */

    let resources = use_resource(move || async move {
        while let Ok(amount) = DB::count_tracks().await {
            if amount == 0 && tasks.check_all_finished().await > 0 {
                sleep(Duration::from_secs(5)).await;
            } else {                   
                break;
            }
        }
        match DB::get_tracks(offset(), limit()).await {
            Ok(output) => output,
            Err(err) => {
                navigator.replace(Route::SomeError{ what: "track_list - get tracks".to_string(), err: err.to_string()});
                Vec::new()
            },
        }

    });

    
    match &*resources.read_unchecked() {
        None=>loading(),
        Some(tracks) => {
            rsx! { 
                //"Songs: {tracks_count}, {tracks_index_time}"
                table {
                    class: "sortable PLAYLIST",
                    tr {
                        th{ "Title" },
                    },
                    {tracks.iter().map(|track| {
                        let id = track.id.clone();
                        rsx!{
                            tr { 
                                onclick: move |_| {
                                let value = id.clone();
                                async move {
                                    //let id = track.id.clone();
                                    player.play_selected_song(value).await;
                                }
                                },
                                td { "{track.title}" },
                                td { "" }
                            }
                        }
                    })}
                }
                
                    
            }
        }, 
    }
}