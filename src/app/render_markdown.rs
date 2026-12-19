use leptos::{server, server_fn::ServerFnError};
#[server]
pub async fn render_markdown(p: String) -> Result<(Option<String>, String), ServerFnError> {
    use std::{fs, path::PathBuf};

    use comrak::{Arena, parse_document};

    use crate::app::parse_markdown::{BlogFormatter, extract_title};

    // なんか与え方考えるかも
    let root = PathBuf::from("/data/")
        .canonicalize()
        .map_err(|_| ServerFnError::new("panic!(\"500\")"))?;
    let mut path = root.clone();
    path.push(p);
    let path = path
        .canonicalize()
        .map_err(|_| ServerFnError::new("unimplemented!(\"404\")"))?;
    if path.starts_with(root) {
        let md = fs::read_to_string(path).map_err(|_| ServerFnError::new("panic!(\"500\")"))?;

        let arena = Arena::new();
        let mut options = comrak::options::Options::default();
        let ext = &mut options.extension;
        ext.table = true;

        ext.math_dollars = true;

        ext.inline_code_attributes = true;

        let ast = parse_document(&arena, &md, &options);

        let mut s = String::new();
        BlogFormatter::format_document(ast, &options, &mut s)
            .map_err(|_| ServerFnError::new("panic!(\"500\")"))?;
        Ok((extract_title(ast), s))
    } else {
        Err(ServerFnError::new("unreachable!(\"403\")"))
    }
}
