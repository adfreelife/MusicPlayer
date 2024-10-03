

use dioxus::prelude::*;
use crate::routes::{
    first_setup::FirstSetup,
    home::Home,
    error::SomeError,
    on_start::Loading,
    settings::Settings,
};

use super::error::RouteError;

#[derive(Routable, PartialEq, Clone, Debug)]
pub enum Route {
    #[route("/firstTime")]
    FirstSetup,
    #[route("/home")]
    Home,
    #[route("/error")]
    SomeError { err: RouteError },
    #[route["/"]] 
    Loading,
    #[route("/settings")]
    Settings,
}
