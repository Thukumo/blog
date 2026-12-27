use leptos::{
    attr::{Checked, Value},
    html::*,
    prelude::*,
};
use leptos_meta::{
    Meta, MetaProps, MetaTags, Stylesheet, StylesheetProps, Title, TitleProps, provide_meta_context,
};
use leptos_router::{
    components::{Form, FormProps, Route, RouteProps, Router, RouterProps, Routes, RoutesProps},
    hooks::{use_params_map, use_query_map},
    path,
};

use crate::app::{
    parse_markdown,
    render_markdown::{self, list_posts},
};

pub fn shell(options: LeptosOptions) -> impl IntoView {
    (
        leptos::tachys::html::doctype("html"),
        html()
            .lang("ja")
            .attr("prefix", "og: https://ogp.me/ns#")
            .child((
                head().child((
                    meta().charset("utf-8"),
                    meta()
                        .name("viewport")
                        .content("width=device-width, initial-scale=1"),
                    AutoReload(AutoReloadProps::builder().options(options.clone()).build()),
                    HydrationScripts(HydrationScriptsProps::builder().options(options).build()),
                    MetaTags(),
                    link().rel("icon").href("/tsukumo.svg"),
                )),
                body().child(App),
            )),
    )
}

// どう与えてやれば良いんですかね ENVは違う気もする
const BLOG_TITLE: &str = "つくものブログ";

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    Router(
        RouterProps::builder()
            .children(ToChildren::to_children(|| {
                (
                    Stylesheet(StylesheetProps::builder().href("/style.css").build()),
                    Title(
                        TitleProps::builder()
                            .formatter(|val| format!("{val} - {BLOG_TITLE}"))
                            .build(),
                    ),
                    header().child(
                        span().style(("background-color", "#b0c4ec")).child((
                            img()
                                .src("/tsukumo.svg")
                                .alt("つくものアイコン")
                                .style(("width", "1.5em")),
                            a().href("/").child(BLOG_TITLE),
                            a().href("/posts").class("header-nav").child("記事一覧"),
                        )),
                    ),
                    Routes(
                        RoutesProps::builder()
                            .fallback(|| {
                                ErrPage(ErrPageProps::builder().code(404).desc("Not Found").build())
                            })
                            .children(ToChildren::to_children(|| {
                                (
                                    Route(
                                        RouteProps::builder()
                                            .path(path!("/"))
                                            .view(|| {
                                                (
                                                    p().child("Hello world!"),
                                                    h2().child("新着記事5件"),
                                                    ArticleList(
                                                        ArticleListProps::builder()
                                                            .count(Some(5))
                                                            .build(),
                                                    ),
                                                )
                                            })
                                            .build(),
                                    ),
                                    Route(
                                        RouteProps::builder()
                                            .path(path!("/post/*path"))
                                            .ssr(leptos_router::SsrMode::Async)
                                            .view(Blog)
                                            .build(),
                                    ),
                                    Route(
                                        RouteProps::builder()
                                            .path(path!("/posts"))
                                            .view(|| {
                                                (
                                                    h1().child("記事一覧"),
                                                    ArticleList(
                                                        ArticleListProps::builder()
                                                            .count(None)
                                                            .build(),
                                                    ),
                                                )
                                            })
                                            .build(),
                                    ),
                                    Route(
                                        RouteProps::builder()
                                            .path(path!("/search"))
                                            .view(|| {
                                                let query = RwSignal::new(
                                                    use_query_map()
                                                        .read()
                                                        .get("q")
                                                        .unwrap_or_default(),
                                                );
                                                (
                                                    Form(
                                                        FormProps::builder()
                                                            .method("GET")
                                                            .action("")
                                                            .children(ToChildren::to_children(
                                                                move || {
                                                                    input()
                                                                    .bind(Value, query)
                                                                    .r#type("search")
                                                                    .name("q")
                                                                    .oninput(
                                                                        "this.form.requestSubmit()",
                                                                    )
                                                                },
                                                            ))
                                                            .build(),
                                                    ),
                                                    "Searching: ",
                                                    query,
                                                )
                                            })
                                            .build(),
                                    ),
                                )
                            }))
                            .build(),
                    ),
                )
            }))
            .build(),
    )
}

#[component]
fn Ogp(
    title: String,
    r#type: &'static str,
    url: String,
    description: String,
    image: Option<String>,
) -> impl IntoView {
    (
        Meta(
            MetaProps::builder()
                .property("og:title")
                .content(title)
                .build(),
        ),
        Meta(
            MetaProps::builder()
                .property("og:type")
                .content(r#type)
                .build(),
        ),
        Meta(
            MetaProps::builder()
                .property("og:site_name")
                .content(BLOG_TITLE)
                .build(),
        ),
        Meta(MetaProps::builder().property("og:url").content(url).build()),
        Meta(
            MetaProps::builder()
                .property("og:description")
                .content(description)
                .build(),
        ),
        image.map(|url| {
            Meta(
                MetaProps::builder()
                    .property("og:image")
                    .content(url)
                    .build(),
            )
        }),
    )
}

#[component]
fn Blog() -> impl IntoView {
    let params = use_params_map();
    let path = move || params.read().get("path").unwrap_or_default();
    let post_markdown = Resource::new_blocking(path, render_markdown::get_markdown);
    let post_meta_data = move || {
        Some(parse_markdown::get_metadata(
            post_markdown.read().as_ref()?.as_ref().ok()?,
        ))
    };
    let post_data = LocalResource::new(move || async move {
        match post_markdown.by_ref().await.as_ref() {
            Ok(res) => Ok(render_markdown::render_markdown(res)),
            Err(e) => Err(e.clone()),
        }
    });
    let (get_hide_suppl, set_hide_suppl) = signal(true);
    div().child((
        Suspense(
            SuspenseProps::builder()
                .fallback(move || Title(TitleProps::builder().text(path).build()))
                .children(ToChildren::to_children(move || {
                    move || {
                        let meta_data = post_meta_data().unwrap_or_default();
                        let title = meta_data.title.unwrap_or_else(path);
                        let body = meta_data
                            .description
                            .unwrap_or_else(|| String::from("内容の取得に失敗しました。"))
                            .chars()
                            .take(120)
                            .collect::<String>();
                        (
                            Title(TitleProps::builder().text(title.clone()).build()),
                            Ogp(OgpProps::builder()
                                .title(title)
                                .r#type("article")
                                // TODO ドメイン
                                .url(format!("https://blog.tsukumo.f5.si/post/{}", path()))
                                .description(body)
                                .image(None)
                                .build()),
                        )
                    }
                }))
                .build(),
        ),
        Suspense(
            SuspenseProps::builder()
                .fallback(|| "todo!(\"loading…\")")
                // to_children(に与えたクロージャ)はProps生成時の一度だけ呼ばれるっぽい
                // ので、最終的なchildrenをクロージャにするためには二重に包む必要がある
                .children(ToChildren::to_children(move || {
                    move || {
                        post_data.get().map(|res| match res {
                            Ok(Some(md)) => (
                                div().class("post-header").child((
                                    span().class("post-title").child(format!(
                                        "let {} = |_| {{",
                                        post_meta_data()
                                            .and_then(|m| m.title)
                                            .unwrap_or("_".into())
                                    )),
                                    div().child((
                                        "hide_suppl(",
                                        input()
                                            .r#type("checkbox")
                                            .bind(Checked, (get_hide_suppl, set_hide_suppl)),
                                        ": ",
                                        { move || get_hide_suppl.get().to_string() },
                                        ");",
                                    )),
                                )),
                                article()
                                    .class(("hide-suppl", move || get_hide_suppl.get()))
                                    .inner_html(md),
                                "};",
                            )
                                .into_any(),
                            Ok(None) => "panic!(\"500 parse error\")".into_any(),
                            Err(e) => e.to_string().into_any(),
                        })
                    }
                }))
                .build(),
        ),
    ))
}

// TODO なんとかする
#[component]
fn ArticleList(count: Option<usize>) -> impl IntoView {
    let r_post_list = LocalResource::new(list_posts);
    let post_list = LocalResource::new(move || async move {
        match r_post_list.by_ref().await.as_ref() {
            Ok(lis) => {
                let mut res: Vec<(String, Option<String>)> = Vec::new();
                for p in lis.iter().take(count.unwrap_or(usize::MAX)) {
                    res.push((
                        p.clone(),
                        render_markdown::get_markdown(p.clone())
                            .await
                            .ok()
                            .and_then(|s| parse_markdown::get_metadata(&s).title),
                    ));
                }
                Ok(res)
            }
            Err(e) => Err(e.clone()),
        }
    });
    Suspense(
        SuspenseProps::builder()
            .fallback(|| "todo!(\"loading…\")")
            .children(ToChildren::to_children(move || {
                move || {
                    post_list.get().map(|res| match res {
                        Ok(posts) => ol()
                            .child(
                                posts
                                    .into_iter()
                                    .map(|(path, title)| {
                                        li().child(
                                            a().href(format!("/post/{path}"))
                                                .child(title.unwrap_or(path)),
                                        )
                                    })
                                    .collect::<Vec<_>>(),
                            )
                            .into_any(),
                        Err(_) => p().child("-").into_any(),
                    })
                }
            }))
            .build(),
    )
}

// TODO これ記事のエラーでも使う？
#[component]
fn ErrPage<'a>(code: u16, desc: &'a str) -> impl IntoView {
    div().child((
        p().child(format!("{code} {desc}")),
        img()
            .src(format!("https://http.cat/{code}"))
            .alt(format!("{code} cat"))
            .width("auto")
            .height("auto"),
    ))
}
