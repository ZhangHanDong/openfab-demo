//! blog-site — pure, UI-independent blog + publishing logic.
//!
//! Posts are Markdown files under `content/posts/` with frontmatter
//! (`title`/`date`/`slug`/optional `draft`), bundled at build time via
//! `include_str!` ([`RAW_POSTS`]). These functions parse them, build the
//! published index, and look posts up by slug. The Dioxus CSR UI (wasm32)
//! consumes these functions.

pub mod posts;
pub mod route;

pub use posts::{
    all_published_posts, build_index, lookup_post, markdown_to_html, parse_front_matter,
    parse_post, try_parse_post, FrontMatter, Post, PostError, RAW_POSTS,
};
pub use route::{path_for_route, route_for_path, Route};
