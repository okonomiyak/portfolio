use dioxus::{prelude::*};
use rand::seq::SliceRandom;

use crate::{Route, components::{ProjectsBoxs, WorkBoxs}, data::{PROJECTS, Stack ,Projects}};

/// Home page
#[component]
pub fn Stacks() -> Element {
    let mut ps:Vec<&'static Projects> = PROJECTS.iter().collect();
    ps.shuffle(&mut rand::rng());
    ps.truncate(3);
    rsx! {
        document::Title { "Skills | Iwasite" }
        div {
            id:"Skills",
            div {
                class:"header",
                h1 {"Languages"}
                p {"カードを押すと、その言語の作品が見られます」"}
            }
            WorkBoxs { items:Stack::LANGS.to_vec(),on_link:true}
            div {
                class:"header",
                h1{"Experience"}
            }
            WorkBoxs { items:Stack::TOOLS.to_vec(),on_link:false}
            div {
                class:"header",
                h1 {"random Wroks"}
            }
            ProjectsBoxs{ps: ps,on_img:false}
        }
    }
}