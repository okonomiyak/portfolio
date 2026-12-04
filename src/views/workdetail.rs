use dioxus::{prelude::*};

use crate::{Route, components::ProjectsBoxs, data::Stack};

/// Home page
#[component]
pub fn WorkDetail(lan: Stack) -> Element {
    rsx! {
        document::Title { "{lan.name()} | Iwasite" }
        div {
            id:"Detail",
            nav { class: "crumbs",
                Link { to: Route::Stacks {}, "Stack" }
                " / "
                "{lan.name()}"
            }
            div {
                class:"header",
                h1 {"Works " {lan.name()} }
            }
            ProjectsBoxs { ps: lan.projects().collect(),on_img:false }
        }
    }
}