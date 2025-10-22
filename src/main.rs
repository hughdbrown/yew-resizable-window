//! A Yew WebAssembly application demonstrating window resize tracking.
//!
//! This application displays the current browser window dimensions and updates
//! them in real-time as the window is resized, showcasing reactive state
//! management and browser API integration in Yew.

mod types;
mod hooks;
mod components;

use components::App;

fn main() {
    yew::Renderer::<App>::new().render();
}
