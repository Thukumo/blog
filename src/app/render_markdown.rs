use leptos::{server, server_fn::ServerFnError};

// なんか与え方考えるかも
#[cfg(feature = "ssr")]
const BASE_DIR: &str = "/data/";

pub const END_META: &str = "###END";

#[server]
pub async fn get_markdown(p: String) -> Result<String, ServerFnError> {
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
    tokio::fs::read_to_string(path)
        .await
        .map_err(|_| ServerFnError::new("panic!(\"500 failed to read file\")"))
}

pub fn render_markdown(md: String) -> Option<String> {
    use crate::app::parse_markdown::BlogFormatter;
    use comrak::{Arena, parse_document};

    let arena = Arena::new();
    let mut options = comrak::options::Options::default();
    let ext = &mut options.extension;
    ext.strikethrough = true;
    ext.table = true;
    ext.math_dollars = true;
    ext.shortcodes = true;

    let tmp = md
        .lines()
        .skip_while(|s| !s.starts_with(END_META))
        .skip(1)
        .collect::<Vec<_>>();
    let md = if tmp.is_empty() { md } else { tmp.join("\n") };

    let ast = parse_document(&arena, &md, &options);

    let mut s = String::new();
    BlogFormatter::format_document(ast, &options, &mut s).ok()?;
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
