use std::{collections::VecDeque, fmt::Write as _};

use comrak::{
    create_formatter,
    nodes::{NodeHeading, NodeValue},
};

enum Text<'a> {
    Text(&'a str),
    Html(&'a str),
}

# TODO 全部捨てる
fn hide_suppl(s: &str) -> impl Iterator<Item = Text<'_>> {
    let mut chars = s.char_indices();
    let mut begin = 0;
    let mut depth: usize = 0;
    let mut escaped = false;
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
            if escaped {
                escaped = false;
                continue;
            }
            match c {
                '\\' => {
                    let res = &s[begin..idx];
                    escaped = true;
                    // \の次の文字にする
                    begin = idx + c.len_utf8();
                    return Some(Text::Text(res));
                }
                '(' => {
                    depth += 1;
                    if depth == 1 {
                        let res = &s[begin..idx];
                        // ( 自体を入れたい
                        begin = idx;
                        return Some(Text::Text(res));
                    }
                }
                ')' if depth > 0 => {
                    depth -= 1;
                    if depth == 0 {
                        let end = idx + c.len_utf8();
                        queue.push_back(Text::Html(r#"<span class="suppl"><small>"#));
                        queue.push_back(Text::Text(&s[begin..end]));
                        queue.push_back(Text::Html("</small></span>"));
                        begin = end;
                    }
                }
                _ => {}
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

pub fn extract_title(ast: comrak::nodes::Node<'_>) -> Option<String> {
    let first = ast.first_child()?;
    let level = match first.data().value {
        NodeValue::Heading(ref h) => h.level,
        _ => return None,
    };
    if level != 1 {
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
        | NodeValue::Table(_) => return,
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
