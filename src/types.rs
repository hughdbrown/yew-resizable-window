//! Domain types for window dimensions.
//!
//! This module defines the core data structures used throughout the application
//! for tracking and representing browser window dimensions.

use wasm_bindgen::JsValue;

// Struct to hold the window dimensions.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct WindowSize {
    pub width: u32,
    pub height: u32,
}

impl WindowSize {
    /// Creates a WindowSize from a web_sys::Window reference.
    ///
    /// # Errors
    /// Returns an error if the window dimensions cannot be accessed.
    pub fn from_window(window: &web_sys::Window) -> Result<Self, JsValue> {
        let width = window.inner_width()?.as_f64().unwrap_or(0.0) as u32;
        let height = window.inner_height()?.as_f64().unwrap_or(0.0) as u32;
        Ok(Self { width, height })
    }
}

impl std::fmt::Display for WindowSize {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}x{}", self.width, self.height)
    }
}
