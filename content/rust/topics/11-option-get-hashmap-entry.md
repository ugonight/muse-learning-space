---
id: '11'
groupId: rust-g4
title: Optionを返すgetとHashMapのentry
summary: v.get(5) はpanicせず None を返す。v[5] はpanic。HashMapの entry().or_insert() は「無ければ入れて、どちらでも &mut を返す」定番イディオム。
tags:
- 基本編
- 標準機能
- 復習候補
sortOrder: 11
---

## 失敗がありうる操作はOptionで返す

- `v.get(i)` は `Option<&T>` を返す。範囲外なら `None` で、panicしない。
- `v[i]` は範囲外でpanicする。存在が確実なときだけ使う。
- `HashMap::get(&key)` も `Option<&V>` を返すので、表示すると `Some(2)` のようになる。
- 「失敗がありうる」ことを型で表すのがRust流。呼び出し側は `match` や `if let` で両方の場合を書かされる。

```diagram
caption: get は Some / None の分岐。entry は「ある／ない」どちらの場合も値への &mut を返す。
nodes:
- label: get(&key)
  sub: Some / None を返す
- label: entry(key)
  sub: 有無によらず &mut を返す
  tone: accent
- label: or_insert
  sub: なければ入れて参照を返す
  tone: ok
arrows:
- ／
- →
```

```rust title="get とインデックスの違い"
fn main() {
    let v = vec![10, 20, 30];
    println!("{:?}", v.get(1)); // Some(20)
    println!("{:?}", v.get(5)); // None（panicしない）
    // println!("{}", v[5]);    // panic：範囲外アクセス

    if let Some(x) = v.get(5) {
        println!("{}", x);
    } else {
        println!("範囲外です");
    }

    // Option<&i32> から値を取り出すなら copied()
    let n: Option<i32> = v.get(1).copied();
    println!("{:?}", n); // Some(20)
}
```

## entry API：探して、無ければ入れる

`counts.entry(word)` は、そのキーに対する「場所」を表す `Entry` を返します。`or_insert(0)` は、キーが無ければ0を挿入し、あれば既存の値をそのまま使って、どちら場合も値への `&mut` を返します。だから `*... += 1` でその場でカウントアップできます。

`get` で確認してから `insert` する書き方と違い、ハッシュ表の探索が1回で済み、借用チェッカとも相性がよいのが利点です。

```rust title="単語カウントの定番イディオム" caption="or_insert の代わりに or_default()（Default値）や or_insert_with(|| ...)（遅延生成）もあります。"
use std::collections::HashMap;

fn main() {
    let mut counts = HashMap::new();

    for word in ["a", "b", "a"] {
        *counts.entry(word).or_insert(0) += 1;
    }

    // get は Option<&i32> を返すので表示は Some(2)
    println!("{:?}", counts.get("a")); // Some(2)
    println!("{:?}", counts.get("z")); // None

    // 無いキーをデフォルト値で読みたいとき
    println!("{}", counts.get("z").copied().unwrap_or(0)); // 0
}
```

```cpp title="C++：at は例外、[] は挿入もする" caption="C++の map::operator[] は「無ければ作る」ので entry+or_insert に近いですが、読み取りだけのつもりでも要素が増える落とし穴があります。"
#include <iostream>
#include <map>
#include <string>
#include <vector>

int main() {
    std::vector<int> v{10, 20, 30};
    // v[5] は未定義動作。v.at(5) は std::out_of_range を投げる
    std::cout << v.at(1) << "\n"; // 20

    std::map<std::string, int> counts;
    for (const char* w : {"a", "b", "a"}) {
        counts[w] += 1; // 無ければデフォルト値0で挿入される
    }
    std::cout << counts["a"] << "\n"; // 2
    // ただし counts["z"] と読むだけでも要素が作られてしまう
}
```

```compare
leftLabel: Rust
rightLabel: C++
rows:
- label: 範囲外アクセス
  left: get() は None、[] はpanic
  right: at() は例外、[] は未定義動作
- label: キーが無い場合
  left: get() は None。entry() で挿入と一体化
  right: find() は end()。[] は勝手に挿入
- label: 失敗の表し方
  left: Option<T> という型で強制的に処理させる
  right: 例外・イテレータ・未定義動作が混在
```

## 間違えやすいポイント

- get が返すのは Option<&T>（参照）。値がほしいときは copied() / cloned() や unwrap_or を使う。
- counts["a"] のインデックスアクセスは、キーが無いとpanicする。確実に存在するときだけ使う。
- or_insert(高コストな生成) は、キーがあっても引数が評価される。遅延したいときは or_insert_with を使う。
