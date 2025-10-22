//! UI components for the window resize tracker.
//!
//! This module contains the Yew components that make up the application's
//! user interface, including the main App component that displays window dimensions.

use yew::prelude::*;
use crate::types::WindowSize;
use crate::hooks::use_get_window_size;

/// The main application component.
///
/// Displays the current browser window dimensions and updates them
/// automatically when the window is resized.
#[function_component(App)]
pub fn app() -> Html {
    let size_state: WindowSize = use_get_window_size();

    html! {
        <div class="container">
            <h1>{ "Window Resize Example" }</h1>
            <p>{ format!("{}", size_state) }</p>
        </div>
    }
}
