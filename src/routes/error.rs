use dioxus::prelude::*;

#[derive(Debug, Clone, PartialEq)]
struct ErrorData {
    what: String,
    err: String
} 

impl ErrorData {
    // Constructor for ErrorData
    pub fn new(what: &str, err: &str) -> Self {
        Self {
            what: what.to_string(),
            err: err.to_string(),
        }
    }
}

impl Default for ErrorData {
    fn default() -> Self {
        ErrorData {
            what: "Unknown".to_string(),
            err: "Unknown error".to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum RouteError{
    Err(ErrorData),
    Errs(Vec<ErrorData>)
}

impl Default for RouteError {
    fn default() -> Self {
        Self::Err(ErrorData::default())
    }
}

impl RouteError {

    // Constructor for a single error, now accepting a tuple directly
    pub fn single(what: &str, err: &str) -> Self {
        RouteError::Err(ErrorData::new(what, err))
    }

    // Constructor for multiple errors, now accepting tuples directly
    pub fn multi<T: Into<ErrorData>>(errors: Vec<T>) -> Self {
        RouteError::Errs(errors.into_iter().map(Into::into).collect())
    }

}

impl From<(&str, &str)> for RouteError {
    fn from(tuple: (&str, &str)) -> Self {
        RouteError::single(tuple.0, tuple.1)
    }
}

impl From<Vec<(&str, &str)>> for RouteError {
    fn from(tuples: Vec<(&str, &str)>) -> Self {
        RouteError::multi(
            tuples.into_iter().map(|(what, err)| ErrorData::new(what, err)).collect()
        )
    }
}

#[component]
pub fn SomeError(err: RouteError) -> Element {
    match err {
        RouteError::Err(data) => rsx!{
            div {
                style:"display: flex; justify-content: center; flex-direction: column;padding: 20px;",
                span{
                    style: "color: red; font-size: 20px",
                    "Error: {data.what}"
                }
                div{ 
                    style: "overflow: auto; height: 90vh;",
                    "{data.err}" 
                }}
            },
        RouteError::Errs(data) => rsx!{
            {data.iter().map(|err| {
                rsx! {
                    div {
                        style:"display: flex; justify-content: center; flex-direction: column;padding: 20px;",
                        span{
                            style: "color: red; font-size: 20px",
                            "Error: {err.what}"
                        }
                        div{ 
                            style: "overflow: auto; height: 90vh;",
                            "{err.err}" 
                        }
                    }
                }
            })}}
            
    }

}
    
