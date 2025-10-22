use yew::prelude::*;
use gloo_events::EventListener;
use crate::types::WindowSize;

#[hook]
pub fn use_get_window_size() -> WindowSize {
    let size_state = use_state(WindowSize::default);

    // Use a cloned version of the state handle inside the effect hook.
    let size_state_clone: UseStateHandle<WindowSize> = size_state.clone();

    // The `use_effect_with` hook adds and cleans up the event listener.
    // The dependency list `()` ensures the effect runs only once when the component mounts.
    use_effect_with((), move |_| {
        let handle = {
            // Get the web_sys window object.
            let window = web_sys::window().expect("window not available");

            // Clone the state handle again for the closure.
            let size_state_clone: UseStateHandle<WindowSize> = size_state_clone.clone();

            // Create the resize event listener.
            EventListener::new(&window, "resize", move |_| {
                let current_window = web_sys::window().expect("window not available");
                let first_size: WindowSize = WindowSize {
                    width: current_window.inner_width().expect("Width error").as_f64().unwrap_or(0.0) as u32,
                    height: current_window.inner_height().expect("Height Error").as_f64().unwrap_or(0.0) as u32,
                };
                size_state_clone.set(first_size);
            })
        };

        // Get the initial window size.
        let current_window = web_sys::window().expect("window not available");
        let initial_size = WindowSize {
            width: current_window.inner_width().expect("").as_f64().unwrap() as u32,
            height: current_window.inner_height().expect("").as_f64().unwrap() as u32,
        };
        size_state_clone.set(initial_size);

        // The EventListener will be automatically dropped when the component is unmounted.
        move || drop(handle)
    });

    *size_state
}
