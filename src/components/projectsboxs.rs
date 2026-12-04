use dioxus::prelude::*;

use crate::{Route,data::Projects};

#[component]
pub fn ProjectsBoxs(ps:Vec<&'static Projects>) -> Element {
    rsx!{
        div {
            class:"boxs",
            for p in ps{
                div {
                    class:"box",
                    h2 { "{p.title}" }
                    p { "{p.desc}" }
                    Link { to: Route::ProjectDetail {
                        langs: p.lang.first().map(|l| l.to_string()).unwrap_or_default(),
                        slug: p.slug.to_string(),
                    }, "見る >" }
                }
            }
        }
    }
}