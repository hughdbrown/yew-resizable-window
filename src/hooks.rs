//! Custom Yew hooks for browser window interactions.
//!
//! This module provides reactive hooks that integrate with browser APIs,
//! specifically for tracking window dimensions and responding to resize events.

use yew::prelude::*;
use gloo_events::EventListener;
use crate::types::WindowSize;
use web_sys::{window, Window};

/// Returns the current window size and updates on resize events.
///
/// This hook sets up a resize event listener that automatically
/// cleans up when the component unmounts. The initial size is
/// captured immediately on mount.
///
/// If the window is not available or dimensions cannot be accessed,
/// the hook gracefully returns the default size (0x0).
///
/// # Example
/// ```ignore
/// use crate::hooks::use_get_window_size;
///
/// #[function_component(MyComponent)]
/// fn my_component() -> Html {
///     let size = use_get_window_size();
///     html! { <div>{format!("{}x{}", size.width, size.height)}</div> }
/// }
/// ```
#[hook]
pub fn use_get_window_size() -> WindowSize {
    let size_state = use_state(WindowSize::default);

    // Use a cloned version of the state handle inside the effect hook.
    let size_state_clone: UseStateHandle<WindowSize> = size_state.clone();

    // The `use_effect_with` hook adds and cleans up the event listener.
    // The dependency list `()` ensures the effect runs only once when the component mounts.
    use_effect_with((), move |_| {
        // Get the web_sys window object. If not available, use None.
        let handle: Option<EventListener> = window().map(|window| {
            // Get the initial window size.
            let initial_size: WindowSize = WindowSize::from_window(&window)
                .ok()
                .unwrap_or_default();
            size_state_clone.set(initial_size);

            // Clone the state handle for the resize event closure.
            let size_state_clone: UseStateHandle<WindowSize> = size_state_clone.clone();

            // Clone the window reference for the resize event handler to avoid repeated JS interop calls.
            let window_clone: Window = window.clone();

            // Create the resize event listener.
            EventListener::new(&window, "resize", move |_| {
                let new_size: WindowSize = WindowSize::from_window(&window_clone)
                    .ok()
                    .unwrap_or_default();
                size_state_clone.set(new_size);
            })
        });

        // The EventListener will be automatically dropped when the component is unmounted.
        move || drop(handle)
    });

    *size_state
}
