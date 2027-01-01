---
id: '1'
groupId: rust-g3
title: Rc・Weak・RefCellの役割分担と循環参照
summary: Rcは共有所有、Weakは所有しない弱い参照、RefCellは実行時検査つきの内部可変性。循環参照は片方向をWeakにして断ち切る。
tags:
- スマートポインタ
- 所有権
- 実行時
sortOrder: 1
---

## 3つの役割

- `Rc<T>`：1つの値を複数の所有者で共有する。強い参照カウントが0になった時点で値が解放される。シングルスレッド専用。
- `Weak<T>`：所有しない弱い参照。対象を生かし続けない。使うときは `upgrade()` して `Option<Rc<T>>` を受け取る（生きていれば `Some`、解放済みなら `None`）。
- `RefCell<T>`：共有参照しかなくても中身を変更できる（内部可変性）。借用ルールの検査はコンパイル時ではなく実行時に行われ、違反するとpanicする。
- 典型的な組み合わせは `Rc<RefCell<T>>`。「複数の場所から共有しつつ、中身も変更したい」ときに使う。

## 循環参照でリークする仕組み

2つの `Rc` が互いを指し合うと、外側の変数をすべて `drop` しても強い参照カウントがどちらも1残るため、値は永遠に解放されません。panicは起きず、静かにメモリリークします。

防ぎ方は所有の向きを一方通行にすることです。親→子は `Rc`（所有する）、子→親は `Weak`（所有しない）。子は親を生かし続ける必要がない、という前提が成り立つ場面で使えます。

```diagram
caption: 左：Rc同士の循環はカウントが0にならずリーク。右：子→親をWeakにすると断ち切れる。
nodes:
- label: 親
  sub: Rc<子> で所有
  tone: ok
- label: 子
  sub: Weak<親> は所有しない
  tone: accent
- label: 循環を断ち切る
  sub: カウントが0になり解放
  tone: ok
arrows:
- 所有する →
- ← 弱い参照
```

```rust title="親→子はRc、子→親はWeak" caption="子を作った後から親を設定したい場合は、parent を RefCell<Option<Weak<Parent>>> にして後から入れる形もよく使われます。"
use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Parent {
    children: RefCell<Vec<Rc<Child>>>,
}

struct Child {
    parent: Weak<Parent>,
}

fn main() {
    let parent = Rc::new(Parent {
        children: RefCell::new(Vec::new()),
    });

    let child = Rc::new(Child {
        parent: Rc::downgrade(&parent), // 弱い参照を作る
    });
    parent.children.borrow_mut().push(Rc::clone(&child));

    // 子から親へアクセスするときは upgrade() する
    if let Some(p) = child.parent.upgrade() {
        println!("親はまだ生きている: 子は{}人", p.children.borrow().len());
    }
}
```

```rust title="upgrade()で得たRcが値を生かし続ける"
use std::rc::Rc;

fn main() {
    let a = Rc::new(String::from("hi"));
    let w = Rc::downgrade(&a);
    let b = w.upgrade().unwrap(); // 強い参照を1つ増やす

    drop(a);

    // b が持っているので値は生きていて、upgrade も成功する
    println!("{} {}", b, w.upgrade().is_some()); // hi true
}
```

```cpp title="C++：shared_ptr と weak_ptr" caption="lock() が空の shared_ptr を返したら対象は解放済み。Rustの None に対応します。"
#include <iostream>
#include <memory>
#include <string>

int main() {
    auto a = std::make_shared<std::string>("hi");
    std::weak_ptr<std::string> w = a;

    if (auto b = w.lock()) { // Rust の upgrade() に相当
        std::cout << *b << "\n"; // hi
    }
    a.reset();
    std::cout << std::boolalpha << !w.expired() << "\n"; // false
}
```

```compare
leftLabel: Rust
rightLabel: C++
rows:
- label: 共有所有
  left: Rc<T>（単一スレッド）/ Arc<T>（複数スレッド）
  right: shared_ptr<T>（参照カウントはアトミック）
- label: 弱い参照
  left: Weak<T>、upgrade() → Option<Rc<T>>
  right: weak_ptr<T>、lock() → shared_ptr<T>（空なら解放済み）
- label: 循環参照
  left: Rc同士でリーク。Weakで断ち切る
  right: shared_ptr同士でリーク。weak_ptrで断ち切る
- label: 内部可変性
  left: RefCell<T>（実行時に借用検査、違反でpanic）
  right: 対応する標準型はない。mutable や生ポインタで自己責任
```

## 間違えやすいポイント

- Weakを持っているだけでは対象は生かし続けられない。upgrade() して得た Rc を保持している間だけ生きる。
- Rc<RefCell<T>> で循環を作ると、borrow_mut() のガードが文の終わりで解放されるためpanicはせず、静かにリークする。
- Rcはスレッドをまたげない（SendでもSyncでもない）。スレッド間共有は Arc<T> を使う。
