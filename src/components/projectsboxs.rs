use dioxus::prelude::*;

use crate::{Route, components::ImgView, data::{Projects,STATS}};

#[component]
pub fn ProjectsBoxs(ps:Vec<&'static Projects>,on_img:bool) -> Element {
    rsx!{
        div {
            class:"boxs",
            for p in ps{
                div {
                    class:"box",
                    h2 { "{p.title}" }
                    p { "{p.desc}" }
                    if on_img{
                        ImgView{imgs:p.img.to_vec()}
                    }
                    if let Some(stat) = p.stat() {
                        span { class: "stat", "{stat}" }
                    }
                    Link { to: Route::ProjectDetail {
                        langs: p.lang.first().map(|l| l.to_string()).unwrap_or_default(),
                        slug: p.slug.to_string(),
                    }, "見る >" }
                }
            }
        }
    }
}