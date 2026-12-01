use std::time::Duration;
use dioxus::prelude::*;
use crate::components::scroll_to_child;

#[component]
pub fn Carousel(
    #[props(into)] id: String,
    count: usize,
    #[props(default = 0)] autoplay: u64,   // 自動で進める間隔(秒)。0なら自動で進めない
    children: Element,
) -> Element {
    let mut current = use_signal(|| 0usize);
    let mut paused = use_signal(|| false);
    let track = format!("{id}-track");
    let auto_track = track.clone();   // use_future 用のコピー

    use_future(move || {
        let track = auto_track.clone();   // 非同期ブロックに渡す分
        async move {
            if autoplay == 0 || count < 2 {
                return;
            }
            loop {
                gloo_timers::future::sleep(Duration::from_secs(autoplay)).await;
                if !paused() {
                    scroll_to_child(&track, (current() + 1) % count);
                }
            }
        }
    });

    rsx! {
        div {
            id: "{id}",
            class: "carousel",
            // マウスを乗せている間・触っている間は止める
            onmouseenter: move |_| paused.set(true),
            onmouseleave: move |_| paused.set(false),
            ontouchstart: move |_| paused.set(true),
            ontouchend: move |_| paused.set(false),
            // ...中の slider と buttons は、今までと同じ
            div {
                id: "{track}",
                class: "slider",
                onscroll: move |e| {
                    let total = e.scroll_width() as f64;
                    if total <= 0.0 || count == 0 {
                        return;
                    }
                    let i = (e.scroll_left() as f64 / total * count as f64).round() as usize;
                    let i = i.min(count - 1);
                    if i != current() {
                        current.set(i);
                    }
                },
                {children}
            }
            div { class: "buttons",
                for i in 0..count {
                    button {
                        key: "{i}",
                        class:if i == current() { "dot active" } else { "dot" },
                        "aria-label": "{ i + 1 }枚目へ",
                        onclick: {
                            let track = track.clone();
                            move |_| scroll_to_child(&track, i)
                        },
                    }
                }
            }
        }
    }
}