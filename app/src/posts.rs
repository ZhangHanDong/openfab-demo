//! Pure content pipeline: parse frontmatter + render Markdown, build the
//! published index, and look posts up by slug — all independent of the UI.

use pulldown_cmark::{Parser, html};
use std::fmt;

/// Posts bundled at build time. "Publishing" a post = adding a `content/posts/*.md`
/// file with frontmatter and listing it here; it is then indexed and routed.
pub const RAW_POSTS: &[&str] = &[
    include_str!("../content/posts/hello-world.md"),
    include_str!("../content/posts/static-sites-in-rust.md"),
    include_str!("../content/posts/markdown-front-matter.md"),
];

/// Why a post source could not be parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PostError {
    MissingFrontMatter,
    UnterminatedFrontMatter,
    MissingField(&'static str),
}

impl fmt::Display for PostError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PostError::MissingFrontMatter => write!(f, "missing frontmatter (no leading ---)"),
            PostError::UnterminatedFrontMatter => write!(f, "unterminated frontmatter (no closing ---)"),
            PostError::MissingField(field) => write!(f, "missing required frontmatter field: {field}"),
        }
    }
}

impl std::error::Error for PostError {}

/// Frontmatter for a post. `title`/`date`/`slug` are required; `draft` optional.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrontMatter {
    pub title: String,
    pub date: String,
    pub slug: String,
    pub draft: bool,
}

/// A fully parsed post: metadata + rendered HTML body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Post {
    pub title: String,
    pub date: String,
    pub slug: String,
    pub draft: bool,
    pub body_md: String,
    pub body_html: String,
}

/// Parses a `---`-delimited frontmatter block and the Markdown body, returning a
/// descriptive [`PostError`] on malformed input (names the missing field).
pub fn parse_front_matter(raw: &str) -> Result<(FrontMatter, String), PostError> {
    let raw = raw.trim_start_matches('\u{feff}');
    let mut lines = raw.lines();
    if lines.next().map(str::trim) != Some("---") {
        return Err(PostError::MissingFrontMatter);
    }

    let mut title = None;
    let mut date = None;
    let mut slug = None;
    let mut draft = false;
    let mut closed = false;
    let mut body_lines: Vec<&str> = Vec::new();

    for line in lines {
        if !closed {
            if line.trim() == "---" {
                closed = true;
                continue;
            }
            if let Some((key, value)) = line.split_once(':') {
                let value = value.trim().trim_matches('"').trim_matches('\'').to_string();
                match key.trim() {
                    "title" => title = Some(value),
                    "date" => date = Some(value),
                    "slug" => slug = Some(value),
                    "draft" => draft = value.eq_ignore_ascii_case("true"),
                    _ => {}
                }
            }
        } else {
            body_lines.push(line);
        }
    }

    if !closed {
        return Err(PostError::UnterminatedFrontMatter);
    }

    let front = FrontMatter {
        title: title.ok_or(PostError::MissingField("title"))?,
        date: date.ok_or(PostError::MissingField("date"))?,
        slug: slug.ok_or(PostError::MissingField("slug"))?,
        draft,
    };
    Ok((front, body_lines.join("\n").trim_start().to_string()))
}

/// Renders Markdown to an HTML fragment.
pub fn markdown_to_html(md: &str) -> String {
    let parser = Parser::new(md);
    let mut out = String::new();
    html::push_html(&mut out, parser);
    out
}

/// Parses one raw source into a [`Post`], or a [`PostError`] if malformed.
pub fn try_parse_post(raw: &str) -> Result<Post, PostError> {
    let (fm, body_md) = parse_front_matter(raw)?;
    let body_html = markdown_to_html(&body_md);
    Ok(Post {
        title: fm.title,
        date: fm.date,
        slug: fm.slug,
        draft: fm.draft,
        body_md,
        body_html,
    })
}

/// Lenient variant used by the index: `None` for malformed input.
pub fn parse_post(raw: &str) -> Option<Post> {
    try_parse_post(raw).ok()
}

/// Builds the PUBLISHED index: malformed sources skipped, `draft: true` excluded,
/// ordered newest-first by date. Adding a non-draft post publishes it here.
pub fn build_index(sources: &[&str]) -> Vec<Post> {
    let mut posts: Vec<Post> = sources
        .iter()
        .filter_map(|raw| parse_post(raw))
        .filter(|p| !p.draft)
        .collect();
    posts.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| a.slug.cmp(&b.slug)));
    posts
}

/// The published posts from the bundled [`RAW_POSTS`].
pub fn all_published_posts() -> Vec<Post> {
    build_index(RAW_POSTS)
}

/// Looks up a post by slug; `None` when no post matches.
pub fn lookup_post<'a>(posts: &'a [Post], slug: &str) -> Option<&'a Post> {
    posts.iter().find(|p| p.slug == slug)
}
