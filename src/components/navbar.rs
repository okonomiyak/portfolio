use dioxus::prelude::*;
use crate::{Route, components::{Footer,ThemeToggle}};

/// Shared navbar component.
#[component]
pub fn Navbar() -> Element {
    let mut open = use_signal(|| false);

    let links_class = if open() { "links open" } else { "links" };
    let btn_label = if open() { "メニューを閉じる" } else { "メニューを開く" };

    rsx! {
        nav { class: "navbar",
            //Link { class: "logo", to: Route::Home {}, "Iwasite" }
            div { class: "nav-right",
                div {
                    id: "nav-links",
                    class: "{links_class}",
                    // リンクを押したらメニューを閉じる(クリックは親の div まで伝わる)
                    onclick: move |_| open.set(false),
                    Link { active_class: "active", to: Route::Home {}, "Home" }
                    Link { active_class: "active", to: Route::About {}, "About" }
                    Link { active_class: "active", to: Route::Stacks {}, "Stack" }
                    Link { active_class: "active", to: Route::Newspage {}, "News" }
                }
                ThemeToggle {}
                // スマホのときだけ表示する(CSS で切り替え)
                button {
                    class: "menu-btn",
                    r#type: "button",
                    title: "{btn_label}",
                    "aria-label": "{btn_label}",
                    "aria-expanded": "{open}",
                    "aria-controls": "nav-links",
                    onclick: move |_| open.set(!open()),
                    span {}
                    span {}
                    span {}
                }
            }
        }

        main {
            Outlet::<Route> {}
        }
        Footer {}
    }
}
