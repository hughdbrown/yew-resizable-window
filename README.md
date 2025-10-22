# Purpose

This is a Rust + Yew WebAssembly application that demonstrates window resize tracking in the browser. The application displays the current browser window dimensions and updates them in real-time as the window is resized.

# Development

## Setup
```bash
rustup target add wasm32-unknown-unknown
```

## Running the Development Server
```bash
trunk serve
```
This starts a development server at http://127.0.0.1:8000.

## Building
```bash
trunk build
```

# Gotchas
1. There are a lot of calls to clone required
2. The function that contains the `use_state` hook needs to have a name that starts with `use_` and needs the `[hook]` trait.
3. The `index.html` needs a `<body>` even if it is empty.

