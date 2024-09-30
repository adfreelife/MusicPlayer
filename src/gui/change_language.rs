use dioxus::prelude::*;
use dioxus_sdk::i18n::*;

#[component]
pub fn change_language() -> Element {
    let mut i18 = use_i18();
    rsx! {
        select {
            oninput: move |ev| {
                i18.set_language(ev.value().parse().unwrap())
            },
            {(i18.language_list().iter()).map(|(id, name)| {
                rsx! { option { 
                    value: id.to_string(), 
                    selected: if i18.selected_language.read().eq(id) {"true"} else {"false"} ,
                    "{name}" }}
            })}
        }
    }
}