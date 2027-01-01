---
id: '9'
groupId: rust-g1
title: シャドーイングとmut
summary: let で同名の変数を再宣言するのは再代入ではなく新しい変数の作成。型も変えられる。同じ変数を書き換えるのが mut。
tags:
- 基本編
- 文法
sortOrder: 9
---

## 2つの仕組みの違い

- `let x = ...; let x = ...;` は**シャドーイング**。同名の新しい変数が作られ、古い変数は名前で参照できなくなる。
- `let mut x = ...; x = ...;` は**再代入**。同じ変数の中身を書き換えるので、型は変えられない。
- シャドーイングでは型を変えられる。`let x = "42";` の後に `let x: i32 = x.parse().unwrap();` と書ける。
- 変換の途中結果にいちいち別名を付けなくてよいのが利点。`let spaces = "   "; let spaces = spaces.len();` のような書き方が定番。

```diagram
caption: シャドーイングは同名の新しい変数を作る。mut の再代入とは別物。
nodes:
- label: let x = 1
  sub: 最初の x
- label: let x = x + 1
  sub: 同名の新しい変数
  tone: accent
- label: mut の再代入
  sub: 同じ変数への代入とは別物
arrows:
- →
- ≠
```

```rust title="シャドーイングで12になる"
fn main() {
    let x = 5;
    let x = x + 1; // 新しい x（6）。右辺の x は古い方
    let x = x * 2; // さらに新しい x（12）
    println!("{}", x); // 12

    // 型も変えられる
    let s = "42";
    let s: i32 = s.parse().unwrap();
    println!("{}", s + 1); // 43

    // mut は同じ変数の書き換え。型は固定
    let mut count = 0;
    count += 1;
    println!("{}", count); // 1
    // count = "one"; // エラー：型が違う
}
```

```cpp title="C++：同スコープでの再宣言はできない" caption="C++でシャドーイングできるのは内側のスコープだけ。同じスコープで型を変えて作り直す書き方はできません。"
#include <iostream>

int main() {
    int x = 5;
    // int x = x + 1; // エラー：同じスコープで再宣言できない
    x = x + 1;        // 再代入する（mut 相当がデフォルト）
    {
        int x = 100;  // 内側のスコープなら同名で隠せる
        std::cout << x << "\n"; // 100
    }
    std::cout << x << "\n"; // 6
}
```

```compare
leftLabel: Rust
rightLabel: C++
rows:
- label: デフォルト
  left: 不変。再代入には mut が必要
  right: 可変。再代入が普通
- label: 同名の再宣言
  left: シャドーイングとして可能。型も変えられる
  right: 同スコープでは不可。内側スコープのみ
- label: 変換の書き方
  left: let x = x.len(); のように同名で受け直す
  right: 別名を付けるか、型変換して再代入
```

## 間違えやすいポイント

- シャドーイングしても古い値がその場で drop されるわけではない。所有していた値はスコープ終了時に drop される（名前で触れないだけ）。
- mut を付け忘れて再代入するとコンパイルエラー。逆に、書き換えない変数に mut を付けると警告が出る。
- シャドーイングした後の変数は不変に戻る。書き換えたいなら let mut で宣言し直す。
