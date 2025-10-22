use yew::prelude::*;
use crate::types::WindowSize;
use crate::hooks::use_get_window_size;

#[function_component(App)]
pub fn app() -> Html {
    let size_state: WindowSize = use_get_window_size();

    html! {
        <div class="container">
            <h1>{ "Window Resize Example" }</h1>
            <p>{ format!("Window Width: {}px", size_state.width) }</p>
            <p>{ format!("Window Height: {}px", size_state.height) }</p>
        </div>
    }
}
