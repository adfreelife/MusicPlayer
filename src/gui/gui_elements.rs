use std::collections::{hash_map::Entry, HashMap};
use std::future::Future;
use std::pin::Pin;
use dioxus::prelude::*;

pub fn time_str(value: i32) -> String {
    let seconds = value % 60;
    let total_minutes = value / 60;
    let minutes = total_minutes % 60;
    let hours = total_minutes / 60;

    if hours > 0 {
        format!("{:02}:{:02}:{:02}", hours, minutes, seconds)  // HH:MM:SS
    } else if minutes > 0 {
        format!("{:02}:{:02}", minutes, seconds)  // MM:SS
    } else {
        format!("{}s", seconds)  // SS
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

    pub fn max(&self) -> i64 {
        self.max
    }

    pub fn set(&mut self, value: i64) {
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

    pub fn set_value(&mut self, value: i64) {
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

    pub fn current_index(&self) -> usize {
        self.index
    }

    pub fn current(&self) -> String {
        self.current.clone()
    }


    pub fn set(&mut self, index: usize) {
        if index < self.icons.len() {
            self.index = index;
            self.current = self.icons[self.index].clone();
        }
    }

    pub fn next(&mut self) {
        self.index = (self.index + 1) % self.icons.len();
        self.current = self.icons[self.index].clone();
    }
}