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
    Rust,Java,Python,Csharp,Arduino,Javascript,
    //Use
    Unity,ROS2,Kicad,Git,Github,Proxmox,Docker,Arch,
    //FEATURED
    Featured
}

impl Projects {
    pub fn find(lan:Stack,slug:&str) -> Option<&'static Projects> {
        PROJECTS.iter().find(|p| p.slug == slug && p.lang.contains(&lan))
    }
    pub fn find_by_slug(slug:&str) -> Option<&'static Projects>  {
        PROJECTS.iter().find(|p| p.slug == slug )
    }
    pub fn stat(&self) -> Option<&'static str> {
        STATS.iter().find(|(slug,_)| *slug == self.slug).map(|(_,s)| *s) 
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
        Stack::Csharp, Stack::Arduino, Stack::Javascript,
    ];
    pub const TOOLS: [Stack; 8] = [
        Stack::Unity, Stack::ROS2,Stack::Kicad,Stack::Git, 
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
            Stack::Csharp => StackInfo { name: "Csharp", slug: "csharp",
                img: asset!("/assets/img/lang/csharp.svg"), desc: "Unity" },
            Stack::Arduino => StackInfo { name: "Arduino", slug: "Arduino",
                img: asset!("/assets/img/lang/arduino.svg"), desc: "ESP32 + ディスプレイ" },
            Stack::Javascript => StackInfo { name: "Javascript", slug: "javascript",
                img: asset!("/assets/img/lang/javascript.svg"), desc: "Kubejsやwebサイト" },
            Stack::Unity => StackInfo { name: "Unity", slug: "unity",
                img: asset!("/assets/img/use/unity.svg"), desc: "(C#) ブラウザで遊べるレースゲーム" },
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
            Stack::Featured => StackInfo { name: "Featured", slug: "featured", 
                img: asset!("/assets/img/lang/rust.svg"), desc: "大きいプロジェクト" }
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

pub const STATS: &[(&str, &str)] = &[
    ("sbw-extra-armory","+4000 DL"),
];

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
            slug: "musicyomiagebots",
            title: "読み上げ&音楽再生bot",
            desc: "VOICEVOXでチャットを読み上げ、音楽も同時に流せるDiscord bot。Rust製、Dockerで動作",
            body: "Discordのテキストチャンネルの発言をVOICEVOXで読み上げ、同時にYouTubeやニコニコ動画の音楽も流せるbotです。\n\n\
                【作った理由:既存の読み上げbotでは音楽再生ができなかったため】\n\n\
                読み上げと音楽は、別プロセス・別のDiscordアプリとして動かしています。片方を再起動しても、もう片方は止まりません。音声合成のVOICEVOX ENGINEは別コンテナに分け、HTTP APIでつないでいます。ユーザーごとの話者・速さ・高さの設定や、サーバーごとの辞書はSQLiteに保存しています。\n\n\
                工夫した点:\n\
                ・連投された発言をキューで順番に読み上げる\n\
                ・URL・メンション・絵文字・コードブロックを、読み上げやすい文に変換する\n\
                ・yt-dlpの待ち時間で他の処理が止まらないよう、非同期で呼び出す\n\
                ・音楽のキューはsongbirdに任せ、再生状態の同期を自分で書かずに済むようにした\n\n\
                自宅サーバーでDocker Composeを使って常時動かしています。\n\n\
                【AIとの分担:全体の構成と仕様は自分で決め、実装の一部をClaudeに任せた。動作は実際のサーバーで確認した】",
            url: "https://github.com/okonomiyak/yomiage",
            img: &[],
        lang:&[Stack::Rust, Stack::Featured],
    },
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
        desc: "クラスの宿題を共有して管理するDiscord bot。ブラウザから見られるWebダッシュボード付き",
        body: "クラスの宿題・テスト・タスクを、Discordとブラウザの両方から管理できるbotです。\n\n\
           【作った理由:Discordでお知らせしてくれるtodoが欲しかったため】\n\n\
           宿題は、誰か1人が登録すれば全員に共有され、完了は1人ずつ記録されます。期限は「明日」「金曜」「12/5 13:00」のように気軽に書けます。毎週出る宿題は、翌週の分が自動で登録されます。\n\n\
           Webダッシュボードは、Discordのアカウントでログインして使います。自分とbotの両方が入っているサーバーの情報だけが見られるようにしています。カレンダー表示、達成率、Googleカレンダーへの追加ボタンもあります。\n\n\
           工夫した点:\n\
           ・期限前の通知を、夜22時〜朝7時には送らず、前の晩や朝にずらす\n\
           ・タイムゾーンを指定して期限を解釈し、各自の環境の時刻で表示する\n\
           ・Discordに貼ったURLが画像付きのカードで表示されるよう、OGPに対応した\n\
           ・テストを書き、GitHub Actionsで自動で実行している\n\n\
           技術: Rust(poise / serenity)、axum、SQLite、Discord OAuth2\n\n\
           【実際の利用状況:例「クラスのサーバーで10人が利用」】\n\n\
           【AIとの分担:全体の構成と仕様は自分で決め、実装の一部をClaudeに任せた。動作は実際のサーバーで確認した】",
        url: "https://github.com/okonomiyak/discord_task_bot",
        img: &[asset!("assets/img/projects/og.webp")],
        lang: &[Stack::Rust,Stack::Featured],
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
        desc: "銃Mod「SuperbWarfare」に、武器・防具・車両10種を追加するForge Mod 現在:4000ダウンロード",
        body: "Minecraft 1.20.1(Forge)の銃Mod「SuperbWarfare」に、武器や車両を追加するアドオンです。\n\n\
            主な追加内容:\n\
            ・着弾の直前に3発に分裂するクラスター擲弾と、それを撃つグレネードランチャー\n\
            ・撃った人の視線に合わせて飛行中に曲がる、ワイヤー誘導式ミサイル(SRAW)\n\
            ・飛んできたグレネードを撃ち落とすアクティブ防御システム\n\
            ・フラッシュバン、スタングレネード、投げナイフ、暗視ゴーグル\n\
            ・データで定義した車両10種\n\n\
            工夫した点:\n\
            ・SuperbWarfareの既存の仕組み(弾種の切り替え、弾のエンティティ、車両の組み立て)を使い、本体と同じ操作感にした\n\
            ・1つのjarで、SuperbWarfareの複数のバージョンに対応した\n\
            ・ダメージや範囲などのバランスを、サーバーの設定ファイルで変えられるようにした\n\n\
            【AIとの分担:構成や実装アイデアを私が決め、AIが実装を補助】",
        url: "https://github.com/okonomiyak/SBW-Extra-Armory",
        img: &[],
        lang: &[Stack::Java,Stack::Featured],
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