//! Dioxus web (CSR) UI — wasm32 only. Built on the pure `blog_site` library:
//! `/` lists published posts, `/post/:slug` renders a post's HTML. Mounts to the
//! `#main` element (not `body`) to avoid the blank-page fallback.

use dioxus::prelude::*;
use blog_site::{all_published_posts, lookup_post};

/// Router table — mirrors `blog_site::route::route_for_path`.
#[derive(Routable, Clone, PartialEq)]
enum Route {
    #[route("/")]
    List {},
    #[route("/post/:slug")]
    PostDetail { slug: String },
}

/// Launch the CSR app, mounting onto the `#main` div.
pub fn launch_blog() {
    let cfg = dioxus::web::Config::new().rootname("main");
    LaunchBuilder::new().with_cfg(cfg).launch(app_root);
}

fn app_root() -> Element {
    rsx! {
        Router::<Route> {}
    }
}

#[component]
fn List() -> Element {
    let posts = all_published_posts();
    rsx! {
        header { class: "blog-header", h1 { "My Blog" } }
        main { class: "blog-content",
            ul { class: "post-list",
                for post in posts {
                    li {
                        Link {
                            to: Route::PostDetail { slug: post.slug.clone() },
                            "{post.title}"
                        }
                        span { " — {post.date}" }
                    }
                }
            }
        }
    }
}

#[component]
fn PostDetail(slug: String) -> Element {
    let posts = all_published_posts();
    match lookup_post(&posts, &slug) {
        Some(post) => rsx! {
            main { class: "blog-content",
                article { class: "blog-post",
                    h1 { "{post.title}" }
                    p { em { "{post.date}" } }
                    div { dangerous_inner_html: "{post.body_html}" }
                    p { Link { to: Route::List {}, "Back to all posts" } }
                }
            }
        },
        None => rsx! {
            main { class: "blog-content",
                h1 { "Post not found" }
                p { "No published post matches that slug." }
                p { Link { to: Route::List {}, "Back to all posts" } }
            }
        },
    }
}
