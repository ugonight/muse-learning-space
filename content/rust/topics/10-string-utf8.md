---
id: '10'
groupId: rust-g1
title: 文字列はUTF-8バイト列
summary: '"あいう".len() は文字数の3ではなくバイト数の9。文字数がほしいときは chars().count()。スライスはバイト位置指定で、文字境界を外すとpanic。'
tags:
- 基本編
- 標準機能
- 復習候補
sortOrder: 10
---

## len() はバイト数を返す

Rustの文字列（`str` / `String`）はUTF-8でエンコードされたバイト列です。`len()` が返すのはバイト数で、日本語のひらがなは1文字3バイトなので `"あいう".len()` は9になります。

文字の個数がほしいときは `chars().count()` で3が得られます。ただし `chars()` が数えるのはUnicodeスカラ値の個数で、絵文字の合成や結合文字を含む「見た目の1文字」（書記素クラスタ）とは一致しないことがあります。書記素単位で数えたい場合は `unicode-segmentation` クレートを使います。

```diagram
caption: 「あいう」は3文字・9バイト。スライスできるのは文字境界（0, 3, 6, 9）だけ。
nodes:
- label: あ
  sub: 3バイト (0–3)
- label: い
  sub: 3バイト (3–6)
- label: う
  sub: 3バイト (6–9)
- label: 境界は 0,3,6,9
  sub: 途中では切れない
  tone: accent
arrows:
- +
- +
- '='
```

```rust title="バイト数・文字数・スライス"
fn main() {
    let s = "あいう";
    println!("{}", s.len());           // 9（バイト数）
    println!("{}", s.chars().count()); // 3（文字数）

    // スライスはバイト位置で指定する
    println!("{}", &s[0..3]); // あ
    println!("{}", &s[3..]);  // いう
    // println!("{}", &s[0..1]); // panic：文字の途中では切れない

    // 1文字ずつ回すなら chars()
    for c in s.chars() {
        print!("{} ", c); // あ い う
    }
    println!();

    // バイト列として見たいときは bytes()
    println!("{:?}", s.as_bytes()); // [227, 129, 130, 227, 129, 132, 227, 129, 134]
}
```

```cpp title="C++：std::string::size() もバイト数" caption="C++の std::string も中身はバイト列で、size() はバイト数。ただし文字境界の検査はなく、途中で切ってもエラーになりません。"
#include <iostream>
#include <string>

int main() {
    std::string s = "あいう"; // UTF-8で保持される（環境依存の面はある）
    std::cout << s.size() << "\n";   // 9（バイト数）
    std::cout << s.substr(0, 3) << "\n"; // あ
    // s[0] は 'あ' ではなく先頭の1バイト
    std::cout << static_cast<int>(static_cast<unsigned char>(s[0])) << "\n"; // 227
}
```

```compare
leftLabel: Rust
rightLabel: C++
rows:
- label: 文字列の中身
  left: UTF-8であることが型で保証される
  right: バイト列。エンコーディングは規約
- label: 長さ
  left: len() はバイト数。chars().count() で文字数
  right: size() はバイト数。文字数は自前で数える
- label: 途中で切る
  left: 文字境界を外すとpanic
  right: 検査なし。壊れた文字列ができうる
- label: インデックスアクセス
  left: s[0] はコンパイルエラー（曖昧なため禁止）
  right: s[0] は1バイトを返す
```

## 間違えやすいポイント

- s[0] のような整数インデックスはRustでは使えない。「1バイト目か1文字目か」が曖昧なため、chars().nth(0) などと明示する。
- スライスの範囲はバイト位置。日本語を含む文字列を固定位置で切るとpanicしやすい。char_indices() で境界位置を確認する。
- chars().count() は書記素クラスタ数ではない。家族絵文字や結合文字は複数に数えられる。
