use std::collections::{hash_map::Entry, HashMap};
use std::any::Any;
use std::future::Future;
use std::pin::Pin;
use dioxus::prelude::*;
use surrealdb::sql::value;

pub enum CallbackTypes {
    Icon(Box<dyn Fn(usize) + Send>),
    Slider(Box<dyn Fn(i64) + Send>),
    Other(Box<dyn Fn() + Send>),
    Async(Box<dyn Fn() -> Pin<Box<dyn Future<Output = ()> + Send>> + Send>),
}

struct Callbacks {
    pub(crate) signal: GuiTypes,
    callbacks: Vec<CallbackTypes>,
}

impl Callbacks {
    pub fn new(signal: GuiTypes) -> Self {
        Callbacks {
            signal: signal,
            callbacks: Vec::new(),
        }
    }

    pub fn add_callback(&mut self, callback: CallbackTypes) {
        self.callbacks.push(callback);
    }


    async fn execute_all(&self) {
        for callback_type in &self.callbacks {
            match callback_type {
                CallbackTypes::Other(callback) => callback(),
                CallbackTypes::Icon(callback) => {
                    match self.signal {
                        GuiTypes::Icon(signal) => callback(signal.read().index),
                        _ => {dbg!("Callback_Types::Icon Incorect signal type, should be GUI_Types::Icon");},
                    };
                },
                CallbackTypes::Slider(callback) => {
                    match self.signal {
                        GuiTypes::Slider(signal) => callback(signal.read().value),
                        _ => {dbg!("Callback_Types::Slider Incorect signal type, should be GUI_Types::Slider");},
                    };
                },
                CallbackTypes::Async(callback) => callback().await,
            };
            
        }
    }

    async fn execute_all_value(&self, value: String) {
        
        for callback_type in &self.callbacks {
            match callback_type {
                CallbackTypes::Async(callback) => callback().await,
                CallbackTypes::Other(callback) => callback(),
                CallbackTypes::Icon(callback) => {
                    match self.signal {
                        GuiTypes::Icon(mut signal) => {
                            let value = value.parse().unwrap_or(0);
                            signal.write().set(value);
                            callback(value);
                        },
                        _ => {dbg!("Callback_Types::Icon Incorect signal type, should be GUI_Types::Icon");},
                    };
                },
                CallbackTypes::Slider(callback) => {
                    match self.signal {
                        GuiTypes::Slider(mut signal) => {
                            let value = value.parse().unwrap_or(0);
                            signal.write().set(value);
                            callback(value);
                        },
                        _ => {dbg!("Callback_Types::Slider Incorect signal type, should be GUI_Types::Slider");},
                    };
                },
            };
            
        }
        
    }
}

pub struct SliderData {
    value: i64,
    max: i64,
}

impl SliderData {
    pub fn new() -> Self {
        Self {value: 0, max: 0}
    }

    pub fn value(&self) -> i64 {
        self.value
    }

    pub fn init(&mut self, value: i64) {
        self.max = value;
        self.value = 0;
    }

    pub fn increase(&mut self) -> bool {
        self.value+=100;
        if self.value >= self.max {
            self.value = 0;
            false
        }else {
            true
        }
    }

    pub fn set(&mut self, value: i64) {
        self.value = value;
    }

    pub fn max_str(&self) -> String {

        if self.max == 0 {
            return "--:--:--".to_string();
        }

        let total_seconds = self.max / 1000;
        let seconds = total_seconds % 60;
        let total_minutes = total_seconds / 60;
        let minutes = total_minutes % 60;
        let hours = total_minutes / 60;

        format!("{:02}:{:02}:{:02}", hours, minutes, seconds)
        
    }

    pub fn value_str(&self) -> String {

        if self.max == 0 {
            return "--:--:--".to_string();
        }

        let total_seconds = self.value / 1000;
        let seconds = total_seconds % 60;
        let total_minutes = total_seconds / 60;
        let minutes = total_minutes % 60;
        let hours = total_minutes / 60;

        format!("{:02}:{:02}:{:02}", hours, minutes, seconds)
    }
}


pub struct IconData {
    index: usize,
    current: String,
    icons: Vec<String>,
}

impl IconData {
    pub fn new(default: usize, icons: Vec<String>) -> Self {
        Self {
            index: default,
            current: icons[default].clone(),
            icons: icons,
        }
    }

    fn set(&mut self, index: usize) {
        if index < self.icons.len() {
            self.index = index;
            self.current = self.icons[self.index].clone();
        }
    }

    fn next(&mut self) {
        self.index = (self.index + 1) % self.icons.len();
        self.current = self.icons[self.index].clone();
    }
}





pub enum GuiTypes {
    Icon(Signal<IconData>),
    Text(Signal<String>),
    Slider(Signal<SliderData>),
    Bool(Signal<bool>),
    None
}

impl From<Signal<IconData>> for GuiTypes {
    fn from(signal: Signal<IconData>) -> Self {
        GuiTypes::Icon(signal)
    }
}

impl From<Signal<String>> for GuiTypes {
    fn from(signal: Signal<String>) -> Self {
        GuiTypes::Text(signal)
    }
}

impl From<Signal<SliderData>> for GuiTypes {
    fn from(signal: Signal<SliderData>) -> Self {
        GuiTypes::Slider(signal)
    }
}

impl From<Signal<bool>> for GuiTypes {
    fn from(signal: Signal<bool>) -> Self {
        GuiTypes::Bool(signal)
    }
}

impl From<()> for GuiTypes {
    fn from(_: ()) -> Self {
        GuiTypes::None
    }
}

impl GuiTypes {
    pub const fn is_none(&self) -> bool {
        matches!(*self, GuiTypes::None)
    }

    pub const fn is_some(&self) -> bool {
        !self.is_none()
    }
}

struct GuiMap {
    pub elements: HashMap<String, Callbacks>,
}

impl GuiMap {
    fn new() -> Self {
        Self {
            elements: HashMap::new(),
        }
    }
}

add_context!(GuiMap::new());
use_context!(use_gui, GuiElements, {data: Signal<GuiMap>});

impl GuiElements {
    pub fn add_element(&mut self, element: String, data: GuiTypes) {
        match self.data.write().elements.entry(element) {
            Entry::Occupied(mut entry) => {
                if entry.get().signal.is_none() {
                    entry.get_mut().signal = data;

                }
            }
            Entry::Vacant(entry) => {
                entry.insert(Callbacks::new(data));
            }
        };
    }

    pub fn add_callback(&mut self, element: String, callback: CallbackTypes) {
        match self.data.write().elements.entry(element) {
            Entry::Occupied(mut entry) => {
                entry.get_mut().add_callback(callback);
            }
            Entry::Vacant(entry) => {
                let mut value = Callbacks::new(GuiTypes::None);
                value.add_callback(callback);
                entry.insert(value);
            }
        };
    }

    pub fn get_slider_max_str(&mut self, element: String) -> String {
        if let Some(mut result) = self.data.write().elements.get_mut(&element) {
            if let GuiTypes::Slider(gui_type) = result.signal {
                return gui_type.read().max_str()
            }
        }
        "--:--:--".to_string()
    }

    pub fn get_slider_str(&mut self, element: String) -> String {
        if let Some(mut result) = self.data.write().elements.get_mut(&element) {
            if let GuiTypes::Slider(gui_type) = result.signal {
                return gui_type.read().value_str()
            }
        }
        "--:--:--".to_string()
    }


    pub fn get_slider_max(&mut self, element: String) -> i64 {
        if let Some(mut result) = self.data.write().elements.get_mut(&element) {
            if let GuiTypes::Slider(gui_type) = result.signal {
                return gui_type.read().max
            }
        }
        0
    }

    pub fn get_slider(&mut self, element: String) -> i64 {
        if let Some(mut result) = self.data.write().elements.get_mut(&element) {
            if let GuiTypes::Slider(gui_type) = result.signal {
                return gui_type.read().value()
            }
        }
        0
    }

    pub fn get_text(&mut self, element: String) -> String {
        if let Some(mut result) = self.data.write().elements.get_mut(&element) {
            if let GuiTypes::Text(gui_type) = result.signal {
                return gui_type.read().clone();
            }
        }
        "None".to_string()
    }

    pub fn get_bool(&mut self, element: String) -> bool {
        if let Some(mut result) = self.data.write().elements.get_mut(&element) {
            if let GuiTypes::Bool(mut gui_type) = result.signal {
                return *gui_type.read();  
            }
        }
        false
    }

    pub fn get_icon_index(&mut self, element: String) -> i64 {
        if let Some(mut result) = self.data.write().elements.get_mut(&element) {
            if let GuiTypes::Icon(gui_type) = result.signal {
                return gui_type.read().index as i64
            }
        }
        -1
    }


    pub fn get_icon(&mut self, element: String) -> String {
        if let Some(mut result) = self.data.write().elements.get_mut(&element) {
            if let GuiTypes::Icon(gui_type) = result.signal {
                return gui_type.read().current.clone();
            }
        }
        "None".to_string()
    }

    pub fn next_icon(&mut self, element: String) {
        if let Some(mut result) = self.data.write().elements.get_mut(&element) {
            if let GuiTypes::Icon(mut gui_type) = result.signal {
                gui_type.write().next();
            }
        }
    }

    pub fn set_icon(&mut self, element: String, index: usize) {
        if let Some(mut result) = self.data.write().elements.get_mut(&element) {
            if let GuiTypes::Icon(mut gui_type) = result.signal {
                gui_type.write().set(index);
            }
        }
    }

    pub fn slider_increase(&mut self, element: String) -> bool {
        if let Some(mut result) = self.data.write().elements.get_mut(&element) {
            if let GuiTypes::Slider(mut gui_type) = result.signal {
                return gui_type.write().increase(); 
            }
        }
        false
    }

    pub fn init_slider(&mut self, element: String, value: i64) {
        if let Some(mut result) = self.data.write().elements.get_mut(&element) {
            if let GuiTypes::Slider(mut gui_type) = result.signal {
                gui_type.write().init(value);
                
            }
        }
    }

    pub fn set_slider(&mut self, element: String, value: i64) {
        if let Some(mut result) = self.data.write().elements.get_mut(&element) {
            if let GuiTypes::Slider(mut gui_type) = result.signal {
                gui_type.write().set(value);
                
            }
        }
    }

    pub fn set_text(&mut self, element: String, value: String) {
        if let Some(mut result) = self.data.write().elements.get_mut(&element) {
            if let GuiTypes::Text(mut gui_type) = result.signal {
                *gui_type.write() = value;
                
            }
        }
    }

    pub fn set_bool(&mut self, element: String, value: bool) {
        if let Some(mut result) = self.data.write().elements.get_mut(&element) {
            if let GuiTypes::Bool(mut gui_type) = result.signal {
                *gui_type.write() = value;
                
            }
        }
    }


    pub async fn execute_all(&mut self, element: String) {
        if let Some(mut result) = self.data.write().elements.get_mut(&element) {
            result.execute_all();
        }
    }

    pub async fn execute_all_value(&mut self, element: String, value: String) {
        if let Some(mut result) = self.data.write().elements.get_mut(&element) {
            result.execute_all_value(value);
        }
    }

}