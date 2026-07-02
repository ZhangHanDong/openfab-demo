//! Pure route model mirroring the Dioxus router: `/` -> list, `/post/:slug` ->
//! detail. Unit-testable independent of the UI.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Route {
    List,
    Post { slug: String },
    NotFound,
}

/// Maps a URL path to a [`Route`], matching the Dioxus router table.
pub fn route_for_path(path: &str) -> Route {
    let trimmed = path.trim_end_matches('/');
    if trimmed.is_empty() {
        return Route::List;
    }
    if let Some(slug) = trimmed.strip_prefix("/post/") {
        if !slug.is_empty() && !slug.contains('/') {
            return Route::Post {
                slug: slug.to_string(),
            };
        }
    }
    Route::NotFound
}

/// Canonical path for a route.
pub fn path_for_route(route: &Route) -> String {
    match route {
        Route::List => "/".to_string(),
        Route::Post { slug } => format!("/post/{slug}"),
        Route::NotFound => "/404".to_string(),
    }
}
