---
id: '17'
groupId: rust-g7
title: anyhowとthiserrorの使い分け
summary: アプリケーション側は anyhow でエラーをまとめて受ける。ライブラリ側は thiserror で、利用者が分岐できる独自エラー型を定義する。
tags:
- 基本編
- クレート
- 復習候補
sortOrder: 17
---

## 「誰がエラーを受け取るか」で選ぶ

どちらもエラー処理の定番クレートですが、向いている場面が違います。アプリケーションの `main` のように、最終的に人間へ表示して終わる場所では、種類の違うエラーを `?` でまとめて受けられる `anyhow` が便利です。`.context("...")` で「何をしようとして失敗したか」という文脈も足せます。

一方ライブラリでは、利用者が「IOエラーなら再試行、パースエラーなら入力を促す」のように種類ごとに分岐できる必要があります。`anyhow::Error` は中身が不透明で分岐しにくいため、独自のエラーenumを定義し、`thiserror` で `Display` や `From` 変換の定型実装を自動生成するのが定番です。

```diagram
caption: 最終的に表示して終わるなら anyhow、利用者に分岐させたいなら thiserror。
nodes:
- label: anyhow
  sub: 表示して終わるアプリ向け
  tone: accent
- label: thiserror
  sub: 利用者に分岐させるライブラリ向け
  tone: ok
arrows:
- ／
```

```toml title="Cargo.toml"
[dependencies]
anyhow = "1"
thiserror = "2"
```

```rust title="アプリ側：anyhowでまとめて受ける" caption="anyhow::Result<T> は Result<T, anyhow::Error> の略記です。"
use anyhow::{Context, Result};

fn load_config() -> Result<String> {
    // 種類の違うエラー（IO・パース等）を ? でまとめて受けられる
    let text = std::fs::read_to_string("config.toml")
        .context("設定ファイルの読み込みに失敗")?;
    Ok(text)
}

fn main() -> Result<()> {
    let config = load_config()?;
    println!("{}", config);
    Ok(())
}
```

```rust title="ライブラリ側：thiserrorで独自エラー型" caption="#[from] が From 変換を、#[error(\"...\")] が Display を自動生成します。実行時の魔法ではなく、定型コードの生成です。"
#[derive(Debug, thiserror::Error)]
enum MyError {
    #[error("ファイルが読めません: {0}")]
    Io(#[from] std::io::Error),
    #[error("数値ではありません: {0}")]
    Parse(#[from] std::num::ParseIntError),
}

fn read_number(path: &str) -> Result<i32, MyError> {
    let text = std::fs::read_to_string(path)?; // io::Error -> MyError::Io
    let n: i32 = text.trim().parse()?;         // ParseIntError -> MyError::Parse
    Ok(n)
}

// 利用者は種類ごとに分岐できる
fn handle(result: Result<i32, MyError>) {
    match result {
        Ok(n) => println!("{}", n),
        Err(MyError::Io(_)) => println!("再試行してください"),
        Err(MyError::Parse(_)) => println!("数値を入力してください"),
    }
}
```

```compare
leftLabel: anyhow
rightLabel: thiserror
rows:
- label: 向いている場所
  left: アプリケーション（main・CLI）
  right: ライブラリの公開API
- label: エラー型
  left: anyhow::Error（中身は不透明）
  right: 自分で定義したenum
- label: 分岐のしやすさ
  left: 種類ごとの分岐はしにくい
  right: matchでバリアントごとに分岐できる
- label: 得意なこと
  left: '? で何でも受ける、contextで文脈追加'
  right: Display / From の定型実装を自動生成
```

## 間違えやすいポイント

- 技術的にはどちらでも書けるが、ライブラリの公開APIに anyhow::Error を出すと、利用者が分岐できず困る。
- 逆にアプリ内部で細かいエラーenumを定義し続けると手間が増えるだけ。anyhow で十分なことが多い。
- thiserror は実行時の仕組みではなく derive マクロ。生成されるのは通常の Display / From 実装。
