

use dioxus::prelude::*;
use crate::routes::{
    first_setup::FirstSetup,
    home::Home,
    error::SomeError,
    on_start::Loading,
    settings::Settings,
};

#[derive(Routable, PartialEq, Clone, Debug)]
pub enum Route {
    #[route("/firstTime")]
    FirstSetup,
    #[route("/home")]
    Home,
    #[route("/error")]
    SomeError { what: String, err: String },
    #[route["/"]] 
    Loading,
    #[route("/settings")]
    Settings,
}
