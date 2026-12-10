use leptos::{
    attr::Value,
    ev::{change, click},
    html::*,
    prelude::*,
};

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}

#[component]
fn App() -> impl IntoView {
    let count = RwSignal::new(0);
    let (name, set_name) = signal(String::new());
    let selected = RwSignal::new(0);
    (
        Gomi(GomiProps { count }),
        input().r#type("text").bind(Value, (name, set_name)),
        div().child((
            button()
                .on(click, move |_| {
                    window().alert_with_message(&name.get()).unwrap()
                })
                .child(("Alert \"", name, "\"")),
            button()
                .on(click, move |_| set_name.set("fuga".into()))
                .child("Hoge"),
        )),
        progress().max(20).value(move || count.get()),
        div().child(
            select()
                .on_target(change, move |ev| {
                    selected.set(ev.target().value().parse().unwrap());
                })
                .child(move || {
                    (1..=count.get())
                        .map(|x| option().value(x).child(("No. ", x)))
                        .collect_view()
                }),
        ),
        selected,
        Option::<i32>::None,
        p().child((
            "Double count: ",
            move || count.get() * 2,
            br(),
            ul().child(move || {
                (1..=count.get())
                    .map(|x| li().child((x, "^2 = ", x * x)))
                    .collect_view()
            }),
        )),
    )
}

#[component]
fn Gomi(count: RwSignal<i32>) -> impl IntoView {
    div().child((
        button()
            .on(click, move |_| *count.write() += 1)
            .style(("color", move || (count.get() % 2 == 1).then_some("red")))
            .child(("Click me: ", count)),
        button().on(click, move |_| count.set(0)).child("Reset"),
    ))
}
