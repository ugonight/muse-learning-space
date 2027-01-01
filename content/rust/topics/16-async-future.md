---
id: '16'
groupId: rust-g7
title: async fnはFutureを返す
summary: async fn を呼んでも中身はすぐ実行されず、impl Future<Output = T> が返る。駆動するのは tokio などのランタイムと .await。
tags:
- 基本編
- クレート
- 復習候補
sortOrder: 16
---

## Futureは「将来の計算」の設計図

`async fn answer() -> i32` を呼ぶと、返ってくるのは `i32` ではなく `impl Future<Output = i32>`、つまり「将来42を返す計算」を表す値です。イテレータの遅延評価に似て、Futureは駆動（poll）されるまで何もしません。

駆動の仕組み（非同期ランタイム）は標準ライブラリに含まれず、`tokio` がデファクトスタンダードです。`#[tokio::main]` がランタイムを用意し、`.await` でFutureの完了を待って中身を取り出します。

```diagram
caption: async fn の呼び出しはFutureを作るだけ。ランタイムがpollし、.await で結果を受け取る。
nodes:
- label: async fn 呼び出し
  sub: Futureを作るだけ
- label: ランタイムが poll
  sub: 実行を進める
  tone: accent
- label: .await
  sub: 結果を受け取る
  tone: ok
arrows:
- →
- →
```

```toml title="Cargo.toml" caption="#[tokio::main] には macros、マルチスレッドランタイムには rt-multi-thread フィーチャが必要です。"
[dependencies]
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

```rust title="tokioでFutureを駆動する"
async fn answer() -> i32 {
    42
}

#[tokio::main]
async fn main() {
    // answer() だけでは何も実行されず、Future が返る
    let future = answer();

    // .await で完了を待ち、中身を取り出す
    let value = future.await;
    println!("{}", value); // 42
}

// ランタイムなしではこう書けない：
// fn main() {
//     let value = answer(); // value は i32 ではなく Future
//     println!("{}", value); // エラー：Future は表示できない
// }
```

## 押さえるポイント

- `.await` は `async fn` や `async` ブロックの中でのみ書ける。
- Futureを「並行に」進めたいときは `tokio::spawn` でタスクとしてランタイムに預ける。
- 非同期コードの中で長時間のブロッキング処理（重い計算や同期I/O）をすると、ランタイムのスレッドを塞いでしまう。
- 標準ライブラリが提供するのは `Future` トレイトと `async`/`.await` の構文まで。実行基盤はクレート任せ。

```cpp title="C++：コルーチンも実行基盤はライブラリ任せ" caption="どちらも「言語は仕組み、ランタイムはライブラリ」という構図ですが、Rustには tokio という事実上の標準があります。"
// C++20のコルーチン（co_await）も、言語が提供するのは
// 中断・再開の仕組みまで。スケジューラ（実行基盤）は
// 標準ライブラリになく、ライブラリごとに用意する。
// Rustで tokio に相当する単一の定番は、C++にはない。
```

```compare
leftLabel: Rust
rightLabel: C++
rows:
- label: 非同期関数の戻り値
  left: impl Future<Output = T>
  right: コルーチンの戻り値型（自前定義が中心）
- label: ランタイム
  left: 標準になし。tokio がデファクト
  right: 標準になし。定番も分散
- label: 待つ構文
  left: future.await
  right: co_await future
```

## 間違えやすいポイント

- async fn を呼んだだけで処理が始まると思わないこと。Futureを .await も spawn もしないと何も起きない（警告が出る）。
- .await を忘れると型が合わずコンパイルエラーになることが多い。エラーメッセージの Future という語が手がかり。
- tokio のフィーチャ指定を忘れると #[tokio::main] が使えない。macros と rt 系が必要。
