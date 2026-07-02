//! blog-site binary entry point. The Dioxus web (CSR) UI compiles only for
//! wasm32; on native/test builds there is nothing to launch (the testable logic
//! is in the `blog_site` library and is exercised by `cargo test`).

#[cfg(target_arch = "wasm32")]
mod app;

#[cfg(target_arch = "wasm32")]
fn main() {
    app::launch_blog();
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    eprintln!("blog-site is a wasm32 (CSR) web app; build it with `trunk build --release`.");
}
