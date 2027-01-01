---
id: '4'
groupId: rust-g2
title: ライフタイム注釈は「関係の宣言」
summary: ライフタイムは寿命を延ばすものではなく、「この参照はあの参照と同じ期間まで有効」という関係をコンパイラに伝える宣言。
tags:
- ライフタイム
- 借用
- コンパイル時
sortOrder: 4
---

## 注釈が伝えるのは関係だけ

ライフタイム注釈は値の寿命を延ばしたり縮めたりしません。「戻り値の参照は、引数の参照が生きている期間までしか使えない」という関係を宣言するだけです。実際の寿命は呼び出し側の変数のスコープで決まります。

関数定義の検査は、実行時の分岐とは無関係に行われます。「この呼び出しでは文字列リテラルだから大丈夫」という事情は、定義側の検査には影響しません。定義はあらゆるライフタイムの組み合わせで安全でなければなりません。

```diagram
caption: 戻り値は x と y の両方が生きている期間（重なり）までしか使えない。
nodes:
- label: x の生存期間
  sub: 長い
- label: 重なり（短い方）
  sub: 戻り値 'a はここまで
  tone: accent
- label: y の生存期間
  sub: 短い
arrows:
- ∩
- ∩
```

```rust title="エラーになる例と直し方"
// エラー：y のライフタイムが 'a と結び付いていないため、
// else 側で y を返す可能性を保証できない
// fn pick<'a>(x: &'a str, y: &str) -> &'a str {
//     if x.len() > y.len() { x } else { y }
// }

// 正しい形：戻り値は x と y の短い方までしか使えない、と宣言する
fn pick<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

fn main() {
    let a = String::from("longer");
    let result;
    {
        let b = String::from("s");
        result = pick(&a, &b);
        println!("{}", result); // longer（b が生きている間だけ使える）
    }
    // println!("{}", result); // エラー：b の寿命が尽きている
}
```

```cpp title="C++：ダングリング参照がコンパイルできる"
#include <string>

const std::string& pick(const std::string& x, const std::string& y) {
    return x.size() > y.size() ? x : y;
}

int main() {
    const std::string& r = pick(std::string("longer"), std::string("s"));
    // 一時オブジェクトは文の終わりで破棄されるので r はダングリング参照
    // 使うと未定義動作。コンパイラは止めてくれない
    return 0;
}
```

```compare
leftLabel: Rust
rightLabel: C++
rows:
- label: 参照の寿命検査
  left: ライフタイムでコンパイル時に検査
  right: なし。ダングリングは未定義動作
- label: 注釈の意味
  left: 参照同士の関係の宣言（寿命は変えない）
  right: 対応する仕組みなし
- label: 省略できる場面
  left: ライフタイム省略規則で多くは自動推論
  right: —
```

## 間違えやすいポイント

- 'static を付ければ長生きするわけではない。実際に 'static な値（文字列リテラル等）でなければ満たせない。
- 引数が1つだけの参照なら省略規則で戻り値と結び付く。引数が複数あると明示が必要になりやすい。
- エラーが出たら「どの参照とどの参照の関係を宣言すべきか」を考える。寿命を延ばそうとしない。
