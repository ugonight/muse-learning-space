---
id: '13'
groupId: rust-g4
title: イテレータの遅延評価
summary: map などのアダプタを付けただけでは何も実行されない。collect() や for などの消費者が要素を引っ張ったときに初めて動く。
tags:
- 基本編
- 標準機能
sortOrder: 13
---

## アダプタは「設計図」、消費者が駆動する

`map`、`filter`、`take` などのイテレータアダプタは、変換の設計図を組み立てるだけで、要素の処理は実行しません。実際にクロージャが呼ばれるのは、`collect()`、`sum()`、`count()`、`for` ループといった**消費者**が要素を1つずつ引っ張ったときです。これを遅延評価と呼びます。

おかげで、途中で打ち切る `take(3)` や `find` は必要な分だけ処理しますし、アダプタを何段重ねても中間コレクションは作られません。C++の ranges（views）も同じく遅延評価です。

```diagram
caption: collect() が要素を引っ張るたびに、map のクロージャが1回ずつ実行される。
nodes:
- label: iter().map(...)
  sub: まだ何も実行されない
- label: collect()
  sub: 要素を引っ張る
  tone: accent
- label: クロージャ実行
  sub: 1要素ごとに1回
  tone: ok
arrows:
- →
- →
```

```rust title="before が先に表示される理由"
fn main() {
    let v = vec![1, 2, 3];

    let iter = v.iter().map(|x| {
        println!("map: {}", x);
        x * 2
    });
    println!("before"); // map はまだ1回も実行されていない

    let doubled: Vec<i32> = iter.collect(); // ここで初めて動く
    println!("after: {:?}", doubled);
}
// 出力:
// before
// map: 1
// map: 2
// map: 3
// after: [2, 4, 6]
```

```rust title="必要な分だけ処理する例"
fn main() {
    // 無限イテレータでも take で打ち切れる
    let first_five: Vec<i32> = (1..).map(|x| x * x).take(5).collect();
    println!("{:?}", first_five); // [1, 4, 9, 16, 25]

    // filter + sum も消費されるまで動かない
    let total: i32 = (1..=10).filter(|x| x % 2 == 0).sum();
    println!("{}", total); // 30
}
```

```cpp title="C++：ranges の views も遅延評価" caption="C++20の ranges views も遅延評価で、Rustのイテレータアダプタと発想が同じです。"
#include <iostream>
#include <ranges>
#include <vector>

int main() {
    std::vector<int> v{1, 2, 3};
    auto view = v | std::views::transform([](int x) {
        std::cout << "map: " << x << "\n";
        return x * 2;
    });
    std::cout << "before\n"; // transform はまだ実行されていない
    for (int x : view) {      // ここで初めて動く
        std::cout << x << "\n";
    }
}
```

```compare
leftLabel: Rust
rightLabel: C++
rows:
- label: 遅延評価
  left: イテレータアダプタ全般
  right: ranges の views（C++20〜）
- label: 駆動する側
  left: collect / sum / for などの消費者
  right: 範囲for・アルゴリズム・to<container>（C++23）
- label: 中間コレクション
  left: 作られない
  right: views では作られない
```

## 間違えやすいポイント

- アダプタを付けただけで消費しないと何も起きない。未使用のイテレータには警告が出る。
- collect() の戻り値の型は推論できないことがある。let v: Vec<_> = ... のように型注釈を付ける。
- iter() は参照、into_iter() は所有権を消費する。ムーブしたいときは into_iter() を使う。
