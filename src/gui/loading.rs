use std::time::Duration;

use dioxus::prelude::*;

use crate::gui::gui_elements::time_str;



pub fn loading() -> Element {
    
    let mut time = use_signal(|| 0);
    use_future(move || async move {

        loop {
            *time.write() += 1;

            tokio::time::sleep(Duration::from_millis(1000)).await;
        }
    });


    rsx!{
        div{ class:"indexing", 
            div{ 
                class: "tooltip", 
                "Indexing database for {time_str(*time.read())}" 
            } 
            div{ class:"loader"}
        }
    }
}