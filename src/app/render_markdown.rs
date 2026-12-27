use leptos::{server, server_fn::ServerFnError};

// なんか与え方考えるかも
#[cfg(feature = "ssr")]
const BASE_DIR: &str = "/data/";

pub const END_META: &str = "###END";

#[derive(serde::Serialize, serde::Deserialize)]
pub struct ArticleString {
    pub meta: Option<String>,
    pub body: String,
}

#[server]
pub async fn get_markdown(p: String) -> Result<ArticleString, ServerFnError> {
    use std::path::PathBuf;
    let root = PathBuf::from(BASE_DIR)
        .canonicalize()
        .map_err(|_| ServerFnError::new("panic!(\"500 Failed to canonicalize BASE_DIR\")"))?;
    let mut path = root.clone();
    path.push(p);
    path.canonicalize()
        .map_err(|_| ServerFnError::new("unimplemented!(\"404 file not found\")"))?
        .starts_with(root)
        .ok_or_else(|| ServerFnError::new("unreachable!(\"403 directory traversal?\")"))?;

    let s = tokio::fs::read_to_string(path)
        .await
        .map_err(|_| ServerFnError::new("panic!(\"500 failed to read file\")"))?;

    let Some(idx) = s.lines().position(|l| l == END_META) else {
        return Ok(ArticleString {
            meta: None,
            body: s,
        });
    };
    let lines = s.lines().collect::<Vec<_>>();
    Ok(ArticleString {
        meta: Some(lines[..idx].join("\n")),
        body: lines[idx + 1..].join("\n"),
    })
}

pub fn render_markdown(article: &ArticleString) -> Option<String> {
    use crate::app::parse_markdown::BlogFormatter;
    use comrak::{Arena, options::Plugins, parse_document, plugins::syntect::SyntectAdapter};

    let adapter = SyntectAdapter::new(Some("Solarized (light)"));

    let arena = Arena::new();
    let mut options = comrak::options::Options::default();
    let ext = &mut options.extension;
    ext.strikethrough = true;
    ext.table = true;
    ext.math_dollars = true;
    ext.shortcodes = true;
    ext.autolink = true;

    let mut plugins = Plugins::default();
    plugins.render.codefence_syntax_highlighter = Some(&adapter);

    let ast = parse_document(&arena, &article.body, &options);

    let mut s = String::new();
    BlogFormatter::format_document_with_plugins(ast, &options, &mut s, &plugins).ok()?;
    Some(s)
}

#[server]
pub async fn list_posts() -> Result<Vec<String>, ServerFnError> {
    use std::cmp::Reverse;
    use std::path::PathBuf;
    use walkdir::WalkDir;
    let root = PathBuf::from(BASE_DIR)
        .canonicalize()
        .map_err(|_| ServerFnError::new("panic!(\"500 Failed to canonicalize BASE_DIR\")"))?;
    let mut res = WalkDir::new(&root)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| {
            entry.file_type().is_file()
                && entry.path().extension().and_then(|e| e.to_str()) == Some("md")
        })
        .filter_map(|file| {
            let btime = file.metadata().ok()?.created().ok()?;
            let path = file.into_path();
            Some((path.strip_prefix(&root).ok()?.to_owned(), btime))
        })
        .collect::<Vec<_>>();
    res.sort_by_key(|f| Reverse(f.1));
    Ok(res
        .into_iter()
        .map(|f| f.0.to_string_lossy().to_string())
        // .map(|(file, time)| (file, time.to_string()))
        .collect())
}
