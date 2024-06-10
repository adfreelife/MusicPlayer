use async_once::AsyncOnce;
use lazy_static::lazy_static;
use std::{path::PathBuf};

use model::{Storage, Record};
use surrealdb::{engine::local::{Db, RocksDb as engineDB}, Error, Surreal};


lazy_static! {
    static ref DB: AsyncOnce<Surreal<Db>> = {
        AsyncOnce::new(async {
            let db = Surreal::new::<engineDB>(get_default_path())
                .await
                .expect("couldn't connect to surrealdb");

            db.use_ns("local")
                .use_db("music")
                .await
                .expect("could not use ns and db");
            db
        })
    };
}


pub fn get_default_path() -> PathBuf {
    let mut db_path = std::env::current_exe().unwrap();
    db_path.pop();
    db_path.push("db");
    db_path
}

pub async fn get_storage() -> Result<Vec<Record>, Error> {
    let db = DB.get().await;
    let result:Result<Vec<Record>, Error> = db.select("storage").await;
    result
}

pub async fn add_storage(path: String) -> Result<Vec<Record>,Error> {
    let db = DB.get().await;

    let result = db.create("storage").content(Storage::new(path.to_string())).await;
    process_directory(&path);
    result
                
}

pub async fn index_music(path: String) {
    
    process_directory(&path);
}



