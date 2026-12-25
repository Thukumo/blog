use std::{collections::VecDeque, fmt::Write as _};

use comrak::{
    create_formatter,
    nodes::{NodeHeading, NodeValue},
};

use crate::app::render_markdown::ArticleString;

enum Text<'a> {
    Text(&'a str),
    Html(&'a str),
}

fn hide_suppl(s: &str) -> impl Iterator<Item = Text<'_>> {
    let mut chars = s.char_indices();
    let mut begin = 0;
    let mut last_percent = false;
    let mut in_sequence = false;
    let mut queue = VecDeque::new();

    std::iter::from_fn(move || {
        loop {
            if let Some(q) = queue.pop_front() {
                return Some(q);
            }
            let Some((idx, c)) = chars.next() else {
                return (!s.is_empty() && begin < s.len()).then(|| {
                    let res = &s[begin..];
                    begin = s.len();
                    Text::Text(res)
                });
            };
            match c {
                '%' if !last_percent => last_percent = true,
                '%' if last_percent => {
                    last_percent = false;
                    if in_sequence {
                        in_sequence = false;
                        let end = idx - c.len_utf8();
                        queue.push_back(Text::Html(r#"<span class="suppl"><small>"#));
                        queue.push_back(Text::Text(&s[begin..end]));
                        queue.push_back(Text::Html("</small></span>"));
                        begin = idx + c.len_utf8();
                    } else {
                        in_sequence = true;
                        let res = &s[begin..idx - c.len_utf8()];
                        begin = idx + c.len_utf8();
                        return Some(Text::Text(res));
                    }
                }
                _ => last_percent = false,
            }
        }
    })
}

create_formatter!(BlogFormatter, {
    NodeValue::Text(ref s) => |context, entering| {
        if entering {
            for text in hide_suppl(s) {
                match text {
                    Text::Text(s) => context.escape(s)?,
                    Text::Html(s) => context.write_str(s)?
                }
            }
        }
    }
});

#[derive(Default, serde::Deserialize)]
pub struct ArticleMetadata {
    pub title: Option<String>,
    pub description: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
}

pub fn get_metadata(s: &ArticleString) -> ArticleMetadata {
    match s.meta.as_deref().and_then(|s| serde_json::from_str(s).ok()) {
        Some(res) => res,
        None => {
            let h1 = "# ";
            let title = s
                .body
                .lines()
                .find(|s| s.starts_with(h1))
                .map(|s| s[h1.len()..].to_string());
            let description = s
                .body
                .lines()
                .filter(|s| !s.starts_with("#"))
                .take(4) // 適当に4行くらい？
                .collect::<Vec<_>>()
                .concat(); // OGP、どうも改行ってしない方が良いらしい
            ArticleMetadata {
                title,
                description: Some(description),
                tags: vec![],
            }
        }
    }
}

pub fn extract_title(ast: comrak::nodes::Node<'_>) -> Option<String> {
    let first = ast.first_child()?;
    if match first.data().value {
        NodeValue::Heading(ref h) => h.level,
        _ => return None,
    } != 1
    {
        return None;
    }
    let mut title = String::new();
    for n in first.descendants() {
        match n.data().value {
            NodeValue::Text(ref s) => title.push_str(s),
            NodeValue::Code(ref c) => title.push_str(&c.literal),
            _ => {}
        }
    }
    Some(title)
}

pub fn extract_body(ast: comrak::nodes::Node<'_>) -> Option<String> {
    let mut res = String::new();
    for child in ast.children() {
        collect_body(&child, &mut res);
    }
    Some(res.split_whitespace().collect::<Vec<_>>().join(" "))
}

fn collect_body(node: &comrak::Node, res: &mut String) {
    match node.data().value {
        NodeValue::Heading(NodeHeading { level: 1, .. })
        | NodeValue::Image(_)
        | NodeValue::List(_)
        | NodeValue::Table(_) => (),
        NodeValue::Text(ref s) => res.push_str(s),
        NodeValue::Code(ref s) => res.push_str(&s.literal),
        NodeValue::CodeBlock(ref s) => {
            res.push_str(&s.literal);
            res.push('\n');
        }
        NodeValue::Math(ref s) => res.push_str(&s.literal),
        NodeValue::MathBlock(ref s) => {
            res.push_str(&s.literal);
            res.push('\n');
        }
        NodeValue::SoftBreak | NodeValue::LineBreak => res.push('\n'),
        _ => {
            for child in node.children() {
                collect_body(&child, res);
            }
        }
    }
}
