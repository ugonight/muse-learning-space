---
id: '3'
groupId: rust-g2
title: 部分的ムーブ
summary: 構造体のフィールドを1つムーブしても、他のフィールドはまだ使える。Rustはフィールド単位で状態を追跡する。
tags:
- 所有権
- ムーブ
- コンパイル時
sortOrder: 3
---

## フィールド単位の状態追跡

Rustは「構造体全体が使えるか」ではなく、フィールド単位でムーブ済みかどうかを追跡しています。`String` のような非 `Copy` 型のフィールドをムーブするとそのフィールドだけが使えなくなり、`u32` のような `Copy` 型のフィールドはそのまま読めます。

ただし構造体全体を使う操作（関数へ渡す、`&u` を取るなど）は、ムーブ済みフィールドがある間はできません。ムーブしたフィールドに新しい値を代入すれば、全体が再び使えるようになります。

```diagram
caption: nameだけムーブ済み。ageは読めるが、u全体は使えない。
nodes:
- label: u.name
  sub: ムーブ済み・使えない
  tone: ng
- label: u.age
  sub: Copyなので読める
  tone: ok
- label: u 全体
  sub: ムーブ済みを含むため使えない
  tone: ng
arrows:
- ／
- ／
```

```rust title="部分的ムーブの例"
struct User {
    name: String,
    age: u32,
}

fn main() {
    let mut u = User {
        name: String::from("Aki"),
        age: 30,
    };

    let name = u.name; // name だけムーブ
    println!("{} {}", name, u.age); // Aki 30（age はまだ読める）
    // println!("{}", u.name); // エラー：ムーブ済み

    u.name = String::from("Ren"); // 代入すれば全体が使えるようになる
    println!("{} {}", u.name, u.age); // Ren 30
}
```

```cpp title="C++：メンバーからムーブした後" caption="C++ではムーブ後のオブジェクトも存在し続け、コンパイラは使用を止めてくれません。"
#include <iostream>
#include <string>
#include <utility>

struct User {
    std::string name;
    int age;
};

int main() {
    User u{"Aki", 30};
    std::string name = std::move(u.name);
    // u.name は「有効だが未規定の状態」。読むと何が入っているか分からない
    std::cout << name << " " << u.age << "\n"; // Aki 30
}
```

```compare
leftLabel: Rust
rightLabel: C++
rows:
- label: ムーブ後の状態
  left: フィールド単位でコンパイル時に追跡。使用はエラー
  right: 有効だが未規定の状態。使用できてしまう
- label: 他のフィールド
  left: そのまま使える
  right: そのまま使える
- label: 復旧
  left: フィールドへ再代入すれば全体が使える
  right: 再代入すれば使える（規約として）
```

## 間違えやすいポイント

- Copy型のフィールド（数値・boolなど）はムーブされずコピーされるので、何度でも読める。
- Dropを実装した型のフィールドは部分的ムーブできない（drop時に全体が必要なため）。
- タプルや配列の要素でも部分的ムーブは起きる。
