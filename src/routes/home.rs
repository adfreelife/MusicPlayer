
use std::{ops::Mul, time::Duration};

use dioxus::prelude::*;
use dioxus_sdk::{i18n::use_i18, translate, utils::window::use_window_size};
use tokio::time::sleep;

use crate::{db::{database as DB, models::{Track, Track_Player}}, gui::{self, loading::loading, player, track_list}, routes::routes::Route, settings::{self, use_player}};





#[component]
pub fn Home() -> Element {
    let mut tasks = DB::get_bg_tasks();
    let navigator = use_navigator();

    let mut items: Signal<Vec<Vec<Track_Player>>> = use_signal(|| Vec::new());
    
    let mut track_count: Signal<i64> = use_signal(|| -1);
    let mut indexing = use_signal(|| true);

    use_future( move || async move {
        while let Ok(amount) = DB::get_track_count().await {
            if amount == 0 && tasks.check_all_finished().await > 0 {
                sleep(Duration::from_secs(1)).await;
            } else {                   
                break;
            }
        }
        let mut offset = 0;
        while tasks.check_all_finished().await > 0 {
            let result_count = DB::get_track_count().await;
            match result_count {
                Ok(count) => {
                    let current = count - (count % 50);
                    *track_count.write() = current;
                    let new_tracks = current - offset;
                    
                    for i in 0..(new_tracks / 50) {
                        let result = DB::get_tracks_player(offset + i*50, 50).await;
                        match result {
                            Ok(current) => {
                                items.push( current);
                            },
                            Err(err) => {
                                navigator.replace(Route::SomeError { err: ("db::get_tracks_player", err.to_string().as_str()).into() });
                            },
                        }
                    }
                    offset += new_tracks;
                },
                Err(err) => {navigator.replace(Route::SomeError { err: ("db::get_track_count", err.to_string().as_str()).into() });},
            };

            sleep(Duration::from_secs(5)).await;
        }

        let result_count = DB::get_track_count().await;
        match result_count {
            Ok(count) => {
                let current = count - (count % 50);
                *track_count.write() = count;
                let new_tracks = current - offset;
                for i in 0..(new_tracks / 50) {
                    let result = DB::get_tracks_player(offset + i*50, 50).await;
                    match result {
                        Ok(current) => {
                            items.push( current);
                        },
                        Err(err) => {
                            navigator.replace(Route::SomeError { err: ("db::get_tracks_player", err.to_string().as_str()).into() });
                        },
                    }
                }
                offset += new_tracks;
                let result = DB::get_tracks_player(offset, 50).await;
                    match result {
                        Ok(current) => {
                            items.push( current);
                        },
                        Err(err) => {
                            navigator.replace(Route::SomeError { err: ("db::get_tracks_player", err.to_string().as_str()).into() });
                        },
                    }
                
            },
            Err(err) => {navigator.replace(Route::SomeError { err: ("db::get_track_count", err.to_string().as_str()).into() });},
        };
        *indexing.write() = false;
    });

    let mut i18 = use_i18();
    
    
    rsx! {
        
        div {
            style: "position:relative; overflow: auto; height: calc(100vh - 80px)",
            class: "playlist",
            div{
                table {
                    class: "PLAYLIST",
                    thead {
                        tr {
                            {settings::get_playlist().map(|v| {
                                rsx!{th{{translate!(i18, v)}}}
                            })}
                        }
                    }
                    track_list::track_list{ items: items }
                      
 
                }
            }
            
        }
        
        player::Player{}

        
        if *indexing.read() {
            {loading()}
        }
    }

    
}