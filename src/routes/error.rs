use dioxus::prelude::*;
use dioxus_sdk::{i18n::*, translate};

#[component]
pub fn SomeError(what: String, err: String) -> Element {
    rsx!{
        div {
            style:"display: flex; justify-content: center; flex-direction: column;padding: 20px;",
            span{
                style: "color: red; font-size: 20px",
                "Error: {what}"
            }
            div{ 
                style: "overflow: auto; height: 90vh;",
                "{err}" 
            }}
        }
}