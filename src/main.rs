mod views;
mod components;
mod data;

use components::{Navbar};
use dioxus::prelude::*;
use views::{Home,WorkDetail,Stacks,PageNotFound,ProjectDetail,About,NewsDetail,Newspage};
use crate::data::Stack;

#[derive(Routable, Clone, PartialEq)]
#[rustfmt::skip]
enum Route {
    #[layout(Navbar)]
        #[route("/")]
        Home {},
        #[route("/about")]
        About {},
        #[route("/stack")]
        Stacks {},
        #[route("/news")]
        Newspage {},
        #[route("/works/:lan")]
        WorkDetail { lan: Stack },
        #[route("/works/:langs/:slug")]
        ProjectDetail { langs: String, slug: String },
        #[route("/news/:slug")]
        NewsDetail { slug: String},
        #[route("/:..route")]
        PageNotFound { route: Vec<String> },   // 必ず最後
}

const FAVICON: Asset = asset!("/assets/favicon.ico");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: data::MAIN_CSS }
        document::Link { rel: "preconnect", href: "https://fonts.googleapis.com" }
        document::Link { rel: "preconnect", href: "https://fonts.gstatic.com", crossorigin: "" }
        // media: "print" にしておくと、画面表示のレンダリングをブロックせずバックグラウンドで読み込める。
        // 読み込み終わったら onload で media を screen 用に戻して適用する。
        document::Link {
            rel: "stylesheet",
            href: "https://fonts.googleapis.com/css2?family=JetBrains+Mono:wght@400;700&display=swap",
            media: "print",
            onload: "this.media='all'",
        }
        Router::<Route> {}
    }
}


