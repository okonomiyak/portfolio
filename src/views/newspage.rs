use dioxus::prelude::*;

use crate::{Route, data::NEWS,data::News};

#[component]
pub fn Newspage() -> Element {
    let items = News::new_sort(NEWS.to_vec());
    rsx! {
        document::Title { "ニュース | Iwasite" }
        div { id: "newspage",
            h1 { "ニュース" }
            for item in items {
                Link {
                    key: "{item.slug}",
                    class: "newsbox",
                    to: Route::NewsDetail { slug: item.slug.to_string() },
                    p { class: "date", "{item.date}" }
                    h3 { "{item.title}" }
                    p { "{item.desc}" }
                }
            }
        }
    }
}