use dioxus::prelude::*;

use crate::{Route, components::ImgView, data::{Projects, Stack}, views::PageNotFound};

#[component]
pub fn ProjectDetail(langs:String,slug:String) -> Element {
    let Some(lan) = Stack::string_to(&langs) else {
        return rsx! { PageNotFound { route: vec![] } };   // return と ; が必要
    };
    let Some(p) = Projects::find(lan, &slug) else {
        return rsx! { PageNotFound { route: vec![] } };   // return と ; が必要
    };
    rsx! {
        document::Title { "{p.title} | Iwasite" }
        article { id: "ProjectDetail",
            nav { class: "crumbs",
                Link { to: Route::Stacks {}, "Stack" }
                " / "
                Link { to: Route::WorkDetail { lan }, "{langs}" }
                " / {p.title}"
            }
            h1 { "{p.title}" }
            ImgView {imgs: p.img.to_vec() }
            p { "{p.body}" }
            h2 { "使った技術" }
            ul {
                for s in p.lang {
                    li { key: "{s}", "{s.name()}" }
                }
            }
            a { class: "bluebutton", href: "{p.url}", "作品 を見る" }
        }   
    }
}