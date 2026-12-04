use dioxus::prelude::*;
use std::{fmt, str::FromStr};

#[derive(Clone, PartialEq)]
pub struct Projects {
    pub slug: &'static str,          // URL用(重複しない英数字とハイフン)
    pub title: &'static str,
    pub desc: &'static str,          // カード用の短い説明
    pub body: &'static str,          // 詳細ページ用の説明
    pub url: &'static str,           // GitHub
    pub img: &'static [Asset],       // 画像がない作品もあるので Option
    pub lang: &'static [Stack],
}

#[derive(Clone, PartialEq)]
pub struct News {
    pub slug: &'static str,
    pub title: &'static str,
    pub desc: &'static str,
    pub body: &'static str,
    pub date: &'static str,
    pub img: &'static [Asset],
    pub projectslug: &'static [&'static str],
}

#[derive(Clone, Copy, PartialEq)]
pub struct StackInfo {
    pub name: &'static str,
    pub slug: &'static str,
    pub img: Asset,
    pub desc: &'static str,
}

#[derive(Clone, Copy, PartialEq)] 
pub enum Stack {
    //Langs
    Rust,Java,Python,Unity,Arduino,Javascript,
    //Use
    ROS2,Kicad,Git,Github,Proxmox,Docker,Arch,
}

impl Projects {
    pub fn find(lan:Stack,slug:&str) -> Option<&'static Projects> {
        PROJECTS.iter().find(|p| p.slug == slug && p.lang.contains(&lan))
    }
    pub fn find_by_slug(slug:&str) -> Option<&'static Projects>  {
        PROJECTS.iter().find(|p| p.slug == slug )
    }
}

impl News {
    pub fn new_sort(mut selfs:Vec<Self>) -> Vec<Self> {
        selfs.sort_by(|a,b| b.date.cmp(&a.date));
        selfs
    }
    pub fn check_projects(self) -> impl Iterator<Item = &'static Projects>{
        let slug = self.projectslug;
        PROJECTS.iter().filter(move | p | slug.contains(&p.slug))
    }
    pub fn find(slug:&str) -> Option<&'static News> {
        NEWS.iter().find(|p| p.slug == slug)
    }
}

impl Stack {
    pub const LANGS: [Stack; 6] = [
        Stack::Rust, Stack::Java, Stack::Python,
        Stack::Unity, Stack::Arduino, Stack::Javascript,
    ];
    pub const TOOLS: [Stack; 7] = [
        Stack::ROS2,Stack::Kicad,Stack::Git, 
        Stack::Github, Stack::Proxmox,Stack::Arch,Stack::Docker,
    ];

    pub fn info(self) -> StackInfo {
        match self {
            Stack::Rust => StackInfo { name: "Rust", slug: "rust",
                img: asset!("/assets/img/lang/rust.svg"), desc: "このサイト、Discordボット" },
            Stack::Java => StackInfo { name: "Java", slug: "java",
                img: asset!("/assets/img/lang/java.svg"), desc: "Minecraft の Mod・アドオン" },
            Stack::Python => StackInfo { name: "Python", slug: "python",
                img: asset!("/assets/img/lang/python.svg"), desc: "自作ニューラルネットワーク" },
            Stack::Unity => StackInfo { name: "Unity", slug: "unity",
                img: asset!("/assets/img/lang/unity.svg"), desc: "(C#) ブラウザで遊べるレースゲーム" },
            Stack::Arduino => StackInfo { name: "Arduino", slug: "arduino",
                img: asset!("/assets/img/lang/arduino.svg"), desc: "ESP32 + ディスプレイ" },
            Stack::Javascript => StackInfo { name: "Javascript", slug: "javascript",
                img: asset!("/assets/img/lang/javascript.svg"), desc: "Kubejsやwebサイト" },
            Stack::ROS2 => StackInfo { name: "ROS2", slug: "ros2",
                img: asset!("/assets/img/use/ros2.svg"), desc: "" },
            Stack::Kicad => StackInfo { name: "Kicad", slug: "kicad",
                img: asset!("/assets/img/use/kicad.svg"), desc: "" },
            Stack::Git => StackInfo { name: "Git", slug: "git",
                img: asset!("/assets/img/use/git.svg"), desc: "" },
            Stack::Github => StackInfo { name: "Github", slug: "github",
                img: asset!("/assets/img/use/github.svg"), desc: "" },
            Stack::Proxmox => StackInfo { name: "Proxmox", slug: "proxmox",
                img: asset!("/assets/img/use/proxmox.svg"), desc: "" },
            Stack::Arch => StackInfo { name: "Arch", slug: "arch",
                img: asset!("/assets/img/use/arch.svg"), desc: "" },
            Stack::Docker => StackInfo { name: "Docker", slug: "docker",
                img: asset!("/assets/img/use/docker.svg"), desc: "" },
        }
    }

    pub fn name(self) -> &'static str { self.info().name }
    pub fn slug(self) -> &'static str { self.info().slug }
    pub fn img(self) -> Asset { self.info().img }
    pub fn desc(self) -> &'static str { self.info().desc }

    pub fn projects(self) -> impl Iterator<Item = &'static Projects> {
        PROJECTS.iter().filter(move |p| p.lang.contains(&self))
    }
    pub fn string_to(s: &str) -> Option<Stack>{
        Self::LANGS.iter().copied().find(|l| l.to_string() == s)
    }
}

impl fmt::Display for Stack {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.slug())
    }
}

impl FromStr for Stack {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // 言語だけを対象にする。/works/git などは404になる
        Stack::LANGS
            .into_iter()
            .find(|v| v.slug() == s)
            .ok_or_else(|| format!("unknown: {s}"))
    }
}
pub const MAIN_CSS: Asset = asset!("/styles/main.scss");

pub const PROJECTS: &[Projects] = &[
    Projects {
        slug:"portfolio",
        title:"Portfolio",
        desc:"このさいと",
        body:"Dioxusを利用し、GithubPageで公開する自分のポートフォリオ",
        url: "https://okonomiyak.github.io/portfolio",
        img: &[],
        lang:&[Stack::Rust],
    },
    Projects {
        slug:"musicyomiagebots",
        title:"読み上げ&音楽再生bot",
        desc:"色々再生discordbot",
        body:"DiscordのVCで読み上げと音楽の再生ができるdiscordbot",
        url: "https://github.com/okonomiyak/yomiage",
        img: &[],
        lang:&[Stack::Rust],
    },
    // ...(Portfolio と 読み上げbot も、同じ形で slug / body / img を足してください)
    Projects {
        slug: "lifegame",
        title: "LifeGame",
        desc: "Linuxターミナル上で動作するLifeGame",
        body: "Rustで書いた、ライフゲームです。Linuxのターミナル上で動きます。",
        url: "https://github.com/okonomiyak/LifeGame-InRust",
        img: &[],
        lang: &[Stack::Rust],
    },
    Projects {
        slug: "discord-task-bot",
        title: "discord_task_bot",
        desc: "タスクの管理discordbot Web付き",
        body: "Discordからタスクを管理できるbotです。Webからも見られるようにしています。",
        url: "https://github.com/okonomiyak/discord_task_bot",
        img: &[asset!("assets/img/projects/og.webp")],
        lang: &[Stack::Rust],
    },
    Projects {
        slug: "squadtp",
        title: "squadtp",
        desc: "BF風FPS用mod 分隊機能",
        body: "BF風FPS用modの分隊機能です。最大4人の分隊を組んで、仲間の位置へのテレポートや、仲間の近くへのスポーンができます。JourneyMapと連携しています。",
        url: "https://github.com/okonomiyak/squadtp",
        img: &[],
        lang: &[Stack::Java],
    },
    Projects {
        slug: "squadtp-conquest",
        title: "squadtp-conquest",
        desc: "BF風FPS用mod ゲーム用",
        body: "BF風FPS用modのうち、ゲームとして遊ぶための機能です。",
        url: "https://github.com/okonomiyak/squadtp-conquest",
        img: &[],
        lang: &[Stack::Java],
    },
    Projects {
        slug: "classloadout",
        title: "classloadout",
        desc: "BF風FPS用mod ロードアウト管理",
        body: "BF風FPS用modの、ロードアウト(装備のセット)を管理する機能です。",
        url: "https://github.com/okonomiyak/classloadout",
        img: &[],
        lang: &[Stack::Java],
    },
    Projects {
        slug: "modroster",
        title: "ModRoster",
        desc: "マルチプレイmod管理用",
        body: "マルチプレイで、参加者のmod構成を管理するためのmodです。",
        url: "https://github.com/okonomiyak/ModRoster",
        img: &[],
        lang: &[Stack::Java],
    },
    Projects {
        slug: "sbw-extra-armory",
        title: "SBW-Extra-Armory",
        desc: "SBWアドオンmod",
        body: "SuperbWarfare(SBW)の追加武器パックです。グレネードランチャー付きカービン、ナイフ、グレネード、SRAWなどを追加します。",
        url: "https://github.com/okonomiyak/SBW-Extra-Armory",
        img: &[],
        lang: &[Stack::Java],
    },
    Projects {
        slug: "campus-sky-attack",
        title: "Campus Sky Attack",
        desc: "高専祭用ゲーム(unity) ランキング付き(rust/api)",
        body: "高専祭向けに作った、ブラウザで遊べるUnityのゲームです。ランキングは、Rust製のAPIで管理しています。",
        url: "https://race.iwa.me.uk",
        img: &[asset!("assets/img/projects/sky/help.png"),asset!("assets/img/projects/sky/sky-2.png"),asset!("assets/img/projects/sky/sky-3.png"),asset!("assets/img/projects/sky/sky-4.png")],
        lang: &[Stack::Unity, Stack::Rust],
    },
    Projects {
        slug: "neural-network",
        title: "ニューラルネットワーク",
        desc: "MNISTのデータセットを、フルスクラッチのニューラルネットワークで分類するスクリプト",
        body: "MNISTのデータセットを、フルスクラッチで作ったニューラルネットワークで分類するスクリプトです。",
        url: "https://colab.research.google.com/drive/1s8RHL4h316pDuKj6tsQbAZ9ivsv1I5xX?usp=sharing",
        img: &[asset!("assets/img/projects/pg1/pg1-6-1.png"),asset!("assets/img/projects/pg1/pg1-6-2.png"),asset!("assets/img/projects/pg1/pg1-6-3.png"),asset!("assets/img/projects/pg1/pg1-6-4.png")],
        lang: &[Stack::Python],
    },
    Projects {
        slug: "minecraft-vote-kubejs",
        title: "マインクラフト 投票スクリプト",
        desc: "kubejsで投票を行うスクリプト",
        body: "KubeJSで書いた、Minecraft内で投票を行うスクリプトです。",
        url: "https://github.com/okonomiyak/minecraft-vote-kubejs",
        img: &[],
        lang: &[Stack::Javascript],
    },
    Projects {
        slug: "lc7981",
        title: "lc7981(ディスプレイ)",
        desc: "lc7981をArudinoで動かすコード",
        body: "Arduinoでlc7981のディスプレイを制御するコードです。",
        url: "https://github.com/okonomiyak/lc7981-board",
        img: &[asset!("assets/img/projects/IMG_20261107_0217352.webp")],
        lang: &[Stack::Arduino],
    },
];

pub const NEWS: &[News] = &[
    News {
        slug: "kousen2026",
        title: "高専祭(2026)",
        desc: "高専祭の出し物として、スマホで遊べるドローンレースゲーム「キャンパス・スカイアタック」を公開しました。",
        body: "2026年の高専祭で、スマホのブラウザからすぐ遊べるミニゲーム「キャンパス・スカイアタック」を出しました。\n\n\
               遊び方は、ドローンを操縦して、学校のコースを3周し、タイムを競うタイムアタックです。コースの背景は、学校の案内図をもとに、自分で描き起こした真上からのキャンパスマップです。\n\n\
               ゲームは Unity(2D、真上視点)で作り、WebGL として書き出して、ウェブサイトに埋め込みました。操作は、スマホの傾きではなく、画面のドラッグとボタンです。埋め込んだ画面の中では、傾きのセンサーの許可が通りにくいため、この方式に変えました。\n\n\
               Unity から使うAPIは、Rust で自作しました。サーバーは自宅サーバーで動かしています。",
        date: "2026-11-07",
        img: &[],
        projectslug: &["campus-sky-attack"],
    },
    News {
        slug: "pg1-04",
        title: "プログラミング1 課題4:ニューラルネット",
        desc: "プログラミング1の課題4として、機械学習ライブラリを使わずに、手書き数字(MNIST)を0〜9に分類するニューラルネットワークをゼロから実装しました。",
        body: "【概要】\n\
               このプログラムは、外部の機械学習ライブラリを使わずに、行列演算からゼロから実装した(フルスクラッチの)ニューラルネットワークで、手書き文字画像(MNIST)を「0」から「9」までの数字に分類します。\n\n\
               ネットワークは、入力層784(28×28pxの画像)、隠れ層128、出力層10の2層構造です。隠れ層の活性化関数にはReLU、出力層にはSoftmaxを使っています。学習には、1サンプルずつ勾配を計算して重みを更新する確率的勾配降下法(SGD)を使い、損失関数には交差エントロピー誤差を使っています。\n\n\
               この構造は、3Blue1Brown Japan氏のニューラルネットワークの解説動画を参考にして作りました。また、MNISTデータセットを自動でダウンロードするようにして、実行する人の手間を減らしました。\n\n\
               【操作方法】\n\
               実行するだけです。訓練データ10,000件を1件ずつ学習し、1,000件ごとに損失(loss)と経過時間がコンソールに表示されます。学習が終わると、損失が最小だった時点のパラメータを使って、テストデータ2,000件で評価します。\n\n\
               【制作者のコメント】\n\
               いちばんこだわったのは、ライブラリに頼らず、順伝播から逆伝播まで自分で数式を追って実装した点です。numpyの処理も、一つずつ調べながら実装しました。\n\n\
               苦労したのは、出力層の誤差を隠れ層へ逆向きに伝える部分(逆伝播)です。隠れ層には128個、出力層には10個のニューロンがあり、それぞれが「重み」でつながっています。そのため、出力層で計算した誤差を隠れ層に戻すには、重み行列を転置(縦横を入れ替える)してから、行列とベクトルの積を計算する必要がありました。さらに、隠れ層ではReLU(負の値を0にする関数)を使っているので、順伝播で0になった場所は、逆伝播でも誤差を0として扱わないと数式的に正しくなりません。「どこを転置するか」「どこにReLUのマスクをかけるか」を一つずつ図に描いて確かめ、動画も何度も見返して、ようやく実装できました。今回いちばん頭を使った部分です。\n\n\
               反省点は、乱数のシードを固定していないので、実行するたびに結果が少しずつ変わってしまうことです。再現性を重視するなら、次はシードの固定やログの保存機能も加えたいです。マルチスレッド化もしたかったのですが、今の自分には難しく、断念しました。\n\n\
               小さく身近な数式を積み重ねると、最後には数字を見分けられるようになる。それを自作のコードで確かめられたことが、いちばんの収穫でした。\n\n\
               【作成時間】\n\
               約12時間",
        date: "2026-11-07",
        img: &[asset!("assets/img/projects/pg1/pg1-6-1.png"),asset!("assets/img/projects/pg1/pg1-6-2.png"),asset!("assets/img/projects/pg1/pg1-6-3.png"),asset!("assets/img/projects/pg1/pg1-6-4.png")],
        projectslug: &["neural-network"],
    }
];