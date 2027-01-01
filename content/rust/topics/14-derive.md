---
id: '14'
groupId: rust-g4
title: deriveで自動生成される実装
summary: '#[derive(Debug, Clone, PartialEq)] と書くと、表示・複製・等値比較の実装が自動生成される。clone() は参照を取るので元の値はムーブされない。'
tags:
- 基本編
- 文法
- トレイト
sortOrder: 14
---

## 定型的なトレイト実装をコンパイラに任せる

`#[derive(...)]` は、構造体やenumのフィールド構成から定型的なトレイト実装を自動生成する仕組みです。よく使うのは `Debug`（`{:?}` で表示）、`Clone`（`clone()` で明示的コピー）、`PartialEq`（`==` 比較）、`Copy`、`Default`（デフォルト値）、`Hash`、`PartialOrd` / `Ord` などです。

生成される実装は「全フィールドに同じ操作をして組み合わせる」もので、フィールドの型がそのトレイトを実装していないとderiveできません。`clone()` は `&self` を取るので、呼んでも元の値はムーブされません。

```diagram
caption: derive はフィールド構成から定型実装を生成する。手書きの impl と等価。
nodes:
- label: '#[derive(Debug)]'
  sub: フィールド構成から
- label: 定型 impl を生成
  sub: 手書きと等価
  tone: ok
arrows:
- →
```

```rust title="Debug・Clone・PartialEq" caption="Debug が無いと {:?} で表示できず、PartialEq が無いと == で比較できません。"
#[derive(Debug, Clone, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let a = Point { x: 1, y: 2 };
    let b = a.clone(); // &self を取るので a はムーブされない

    println!("{} {:?}", a == b, a); // true Point { x: 1, y: 2 }
    println!("{:?}", b);            // Point { x: 1, y: 2 }
}
```

## よく使うderive

- `Debug`：`{:?}` / `{:#?}` でのデバッグ表示。ほぼ全ての型に付けておくと便利。
- `Clone`：`clone()` による明示的な複製。`Copy` は暗黙コピーで、`Clone` の実装が前提（deriveでは両方書く）。
- `PartialEq` / `Eq`：`==` 比較。`Eq` は「a == a が常に成り立つ」型用で、浮動小数点を含むと付けられない。
- `Default`：`Point::default()` で全フィールドのデフォルト値から作る。`..Default::default()` の構文でも使う。
- `Hash`：`HashMap` のキーにする。`PartialEq` とセットで付けるのが普通。

```cpp title="C++：コピーは暗黙、比較は default 指定" caption="C++ではコピーが暗黙なのに対し、Rustの複製は clone() と明示します。Debug相当の自動表示もC++にはありません。"
#include <iostream>

struct Point {
    int x;
    int y;
    bool operator==(const Point&) const = default; // C++20
};

int main() {
    Point a{1, 2};
    Point b = a; // コピーは暗黙に行われる（clone の明示は不要）
    std::cout << std::boolalpha << (a == b) << "\n"; // true
    // 表示用の演算子は自前で書く必要がある
}
```

```compare
leftLabel: Rust
rightLabel: C++
rows:
- label: 複製
  left: clone() と明示。Copy型だけ暗黙コピー
  right: コピーコンストラクタが暗黙に呼ばれる
- label: 等値比較
  left: '#[derive(PartialEq)]'
  right: operator== = default（C++20）
- label: デバッグ表示
  left: '#[derive(Debug)] で {:?} 表示'
  right: 対応なし。出力演算子を手書き
- label: 前提条件
  left: 全フィールドがそのトレイトを実装していること
  right: メンバーが比較可能であること
```

## 間違えやすいポイント

- deriveできるのは定型パターンだけ。独自の比較や表示がほしいときは impl を手書きする。
- Copy を付けられるのは全フィールドが Copy のときだけ。String を含む構造体には付けられない。
- Debug は開発者向け表示で、ユーザー向けの Display とは別物。Display はderiveできない。
