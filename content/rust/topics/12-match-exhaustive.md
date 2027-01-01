---
id: '12'
groupId: rust-g1
title: matchの網羅性
summary: matchは全パターンを網羅しないとコンパイルエラー。enumにバリアントを追加したとき、対応漏れをコンパイラが教えてくれる。
tags:
- 基本編
- 文法
sortOrder: 12
---

## すべての場合を書かされる

`match` は、値が取りうるすべてのパターンをカバーしていないとコンパイルエラーになります。enumなら全バリアント、数値なら範囲や `_`（ワイルドカード）で残りをまとめる必要があります。

この厳しさが利点で、後からenumにバリアントを追加すると、対応していない `match` がすべてコンパイルエラーとして浮かび上がります。「新しい状態への対応漏れ」を実行前に検出できるわけです。逆に `_ => {}` でまとめてしまうと、その検出が効かなくなるので、enumではなるべく全バリアントを明示するのが定石です。

```diagram
caption: 全バリアントを書くか、_ で残りをまとめるか。どちらか必須。
nodes:
- label: 全バリアント列挙
  sub: 網羅性チェックOK
  tone: ok
- label: _ ワイルドカード
  sub: 残りをまとめる
  tone: accent
- label: どちらもない
  sub: コンパイルエラー
  tone: ng
arrows:
- または
- ／
```

```rust title="網羅していないとエラーになる" caption="matchは式なので、値を返せます。各アームの型は揃える必要があります。"
enum Direction {
    North,
    South,
    East,
    West,
}

fn label(d: Direction) -> &'static str {
    match d {
        Direction::North => "北",
        Direction::South => "南",
        Direction::East => "東",
        Direction::West => "西",
        // South を書き忘れるとコンパイルエラー：
        // patterns `Direction::South` not covered
    }
}

fn main() {
    println!("{}", label(Direction::East)); // 東

    // 残りをまとめるなら _ を使う
    let n = 3;
    let s = match n {
        0 => "ゼロ",
        1 => "ひとつ",
        _ => "たくさん",
    };
    println!("{}", s); // たくさん

    // 1つのパターンだけ見たいときは if let
    let opt = Some(42);
    if let Some(x) = opt {
        println!("{}", x); // 42
    }
}
```

```cpp title="C++：switchは網羅性が保証されない" caption="C++の switch は case の書き忘れを言語としては止められず、fallthrough（break忘れ）も起きます。"
#include <iostream>

enum class Direction { North, South, East, West };

const char* label(Direction d) {
    switch (d) {
        case Direction::North: return "北";
        case Direction::East:  return "東";
        case Direction::West:  return "西";
        // South を書き忘れてもコンパイルできる（警告が出る場合もある）
    }
    return "?"; // ここに到達する可能性を自分で処理する
}

int main() {
    std::cout << label(Direction::South) << "\n"; // ?
}
```

```compare
leftLabel: Rust (match)
rightLabel: C++ (switch)
rows:
- label: 網羅性
  left: コンパイル時に強制される
  right: 強制されない（警告任せ）
- label: fallthrough
  left: ない。各アームは独立
  right: break を忘れると次へ落ちる
- label: パターン
  left: enum・タプル・構造体・範囲・ガードなど多彩
  right: 整数・enumの定数のみ
- label: 値を返す
  left: 式として値を返せる
  right: 文なので return 等で受ける
```

## 間違えやすいポイント

- _ でまとめた match は、バリアント追加時の対応漏れ検出が効かない。enumでは明示的に書くのが無難。
- ガード（if 条件付きアーム）は網羅性の計算に入らない。ガード付きだけでは「カバーした」ことにならない。
- Option や Result の match で片方を忘れるとエラーになる。これも網羅性のおかげ。
