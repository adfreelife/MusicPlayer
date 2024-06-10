use database::{add_storage};
use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() {
    let default = io_handlers::get_default_path();
    
    if let Some(path) = default {
        let out = add_storage(path).await;
        
    }
    loop {
        sleep(Duration::from_millis(100)).await;
    }
}
