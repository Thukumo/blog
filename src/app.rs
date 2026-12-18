use leptos::{
    attr::{Checked, Value},
    ev::click,
    html::*,
    prelude::*,
};
use leptos_meta::MetaTags;
use leptos_router::{
    components::{Form, FormProps, Route, RouteProps, Router, RouterProps, Routes, RoutesProps},
    hooks::{use_params_map, use_query_map},
    path,
};

// TODO 背景色を#e6e6faにしたい
pub fn shell(options: LeptosOptions) -> impl IntoView {
    (
        leptos::tachys::html::doctype("html"),
        html().lang("ja").child((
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

#[component]
pub fn App() -> impl IntoView {
    Router(
        RouterProps::builder()
            .children(ToChildren::to_children(|| {
                (
                    header().child(
                        span().style(("background-color", "#b0c4ec")).child((
                            // TODO 画像のサイズ
                            img()
                                .src("/tsukumo.svg")
                                .alt("つくものアイコン")
                                .width("20px"),
                            a().href("/").child("つくものブログ"),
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
                                            .view(|| p().child("Hello world!"))
                                            .build(),
                                    ),
                                    Route(
                                        RouteProps::builder()
                                            .path(path!("/post/*path"))
                                            .view(Blog)
                                            .build(),
                                    ),
                                    Route(
                                        RouteProps::builder()
                                            .path(path!("/posts"))
                                            .view(|| p().child("記事一覧を表示するかも"))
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
fn Blog() -> impl IntoView {
    let path = move || use_params_map().read().get("path").unwrap_or_default();
    let title = String::from("ここにタイトルを表示");
    let (get_hide_suppl, set_hide_suppl) = signal(true);
    div().child((
        div().child(("let path = \"", path, "\";")),
        div().child((
            "hide_suppl(",
            input()
                .r#type("checkbox")
                .bind(Checked, (get_hide_suppl, set_hide_suppl)),
            ": ",
            {
                move || {
                    if get_hide_suppl.get() {
                        "true"
                    } else {
                        "false"
                    }
                }
            },
            ");",
        )),
        format!("let {title} = |_| {{"),
        article()
            .style(("margin-left", "1em"))
            .style(("background-color", "#fffaf0"))
            .child("ここに記事を表示"),
        "};",
    ))
}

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
