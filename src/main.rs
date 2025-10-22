mod types;
mod hooks;
mod components;

use components::App;

fn main() {
    yew::Renderer::<App>::new().render();
}
