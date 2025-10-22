# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is a Rust + Yew WebAssembly application that demonstrates window resize tracking in the browser. The application displays the current browser window dimensions and updates them in real-time as the window is resized.

## Development Commands

### Setup
```bash
rustup target add wasm32-unknown-unknown
```

### Development Server
```bash
trunk serve
```
This starts a development server at http://127.0.0.1:8000 (configured in Trunk.toml).

### Build
```bash
trunk build
```

## Architecture

The codebase follows a modular structure with clear separation of concerns:

- **main.rs**: Application entry point that initializes the Yew renderer with the App component
- **types.rs**: Data structures (WindowSize struct)
- **hooks.rs**: Custom Yew hooks for reactive state management
- **components.rs**: Yew UI components

### Key Architectural Patterns

**Custom Hook Pattern**: The `use_get_window_size()` hook (hooks.rs) demonstrates the standard pattern for creating Yew hooks:
- Hook functions must be prefixed with `use_` and annotated with `#[hook]`
- Uses `use_state()` for reactive state management
- Uses `use_effect_with()` for side effects (event listener setup/cleanup)
- Multiple `.clone()` calls are required to satisfy Rust's ownership rules when passing state handles into closures

**Event Listener Management**: The hook uses `gloo_events::EventListener` to:
- Attach a resize event listener to the browser window
- Automatically clean up the listener when the component unmounts (via the effect cleanup closure)
- Set initial window size on mount

**WebAssembly Integration**: The app uses `web-sys` to access browser APIs:
- `web_sys::window()` to get the window object
- `inner_width()` and `inner_height()` to read dimensions
- Values are converted from JsValue to Rust types (f64 → u32)

## Important Gotchas

1. **Clone Requirements**: Yew's reactive system requires extensive use of `.clone()` when passing state handles into closures. This is a fundamental requirement of Rust's ownership system when working with Yew.

2. **Hook Naming Convention**: Custom hook functions must:
   - Start with the `use_` prefix
   - Be annotated with `#[hook]` attribute
   - This is enforced by Yew's macro system

3. **HTML Body Element**: The index.html file must contain a `<body>` element, even if empty. Yew will mount the application into the body.

## Dependencies

- **yew** (0.21): Framework for building web applications with WebAssembly
  - Uses "csr" (client-side rendering) feature
- **web-sys** (0.3.1): Rust bindings to browser Web APIs
  - Requires "Window" and "EventTarget" features
- **wasm-bindgen** (0.2.104): Facilitates communication between WebAssembly and JavaScript
- **gloo** (0.10): Toolkit for working with web APIs in Rust/WASM (used for event listeners)
