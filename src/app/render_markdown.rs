use leptos::{server, server_fn::ServerFnError};

use crate::app::parse_markdown::extract_body;

#[server]
pub async fn get_markdown(p: String) -> Result<String, ServerFnError> {
    use std::path::PathBuf;
    // なんか与え方考えるかも
    let root = PathBuf::from("/data/")
        .canonicalize()
        .map_err(|_| ServerFnError::new("panic!(\"500 base directory not found\")"))?;
    let mut path = root.clone();
    path.push(p);
    path.canonicalize()
        .map_err(|_| ServerFnError::new("unimplemented!(\"404 file not found\")"))?
        .starts_with(root)
        .ok_or_else(|| ServerFnError::new("unreachable!(\"403 directory traversal?\")"))?;
    tokio::fs::read_to_string(path)
        .await
        .map_err(|_| ServerFnError::new("panic!(\"500 failed to read file\")"))
}

pub fn render_markdown(md: String) -> Option<(Option<String>, Option<String>, String)> {
    use crate::app::parse_markdown::{BlogFormatter, extract_title};
    use comrak::{Arena, parse_document};

    let arena = Arena::new();
    let mut options = comrak::options::Options::default();
    let ext = &mut options.extension;
    ext.strikethrough = true;
    ext.table = true;
    ext.math_dollars = true;
    ext.shortcodes = true;

    let ast = parse_document(&arena, &md, &options);

    let mut s = String::new();
    BlogFormatter::format_document(ast, &options, &mut s)
        .is_ok()
        .then(|| (extract_title(ast), extract_body(ast), s))
}
