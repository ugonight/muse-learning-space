---
id: '6'
groupId: rust-g5
title: SendとSync
summary: Sendは「所有権を別スレッドへ移せる」、Syncは「参照を複数スレッドで共有できる」。丸ごと渡す安全性と、みんなで触る安全性は別問題。
tags:
- 並行処理
- スレッド
- コンパイル時
sortOrder: 6
---

## 2つの定義

- `Send`：値の所有権を別スレッドへ移しても安全。
- `Sync`：参照 `&T` を複数スレッドで共有しても安全（正確には `&T` が `Send` であること）。
- どちらもマーカートレイトで、多くの型では構成要素から自動的に決まる。

```diagram
caption: 代表的な型の Send / Sync マトリクス。Cell・RefCellは「渡すのは安全、共有は危険」。
nodes:
- label: Send
  sub: 別スレッドへ渡せる
- label: Sync
  sub: 複数スレッドで共有できる
- label: Cell / RefCell
  sub: SendだがSyncでない
  tone: accent
- label: Mutex / Arc
  sub: SendかつSync
  tone: ok
arrows:
- ／
- →
- ／
```

## なぜCellはSyncでないのか

`Cell<i32>` は `&Cell` という共有参照経由で中身を変更できます。複数スレッドが同時に `&Cell` を持つと、同期なしに読み書きが競合する（データ競合）ため `Sync` ではありません。一方、所有権ごと別スレッドへ移す分には、同時に触る者がいないので `Send` です。

`Rc` は参照カウントがアトミックでないため、移すことも共有することもできません。スレッド間では、カウントをアトミックに更新する `Arc` を使います。`Mutex<T>` はロックで排他制御するため、共有しても安全です。

```rust title="スレッドへ渡せるもの・渡せないもの"
use std::cell::Cell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    // Arc<Mutex<T>> はスレッド間で共有できる
    let counter = Arc::new(Mutex::new(0));
    let c = Arc::clone(&counter);
    let handle = thread::spawn(move || {
        *c.lock().unwrap() += 1;
    });
    handle.join().unwrap();
    println!("{}", counter.lock().unwrap()); // 1

    // Cell は所有権ごと移すなら OK（Send）
    let cell = Cell::new(42);
    thread::spawn(move || println!("{}", cell.get())).join().unwrap();

    // Rc はスレッドへ渡せない（Send でない）のでコンパイルエラー
    // let rc = Rc::new(1);
    // thread::spawn(move || println!("{}", rc));
}
```

```cpp title="C++：型では止められない" caption="C++にはSend/Syncに相当する型レベルの区別が標準ではなく、スレッド安全性はドキュメントと利用者の責任です。"
#include <thread>

int main() {
    int value = 0;
    // 同じ変数を2スレッドから同期なしに書くデータ競合。
    // コンパイルは通ってしまい、未定義動作になる
    std::thread t1([&] { value += 1; });
    std::thread t2([&] { value += 1; });
    t1.join();
    t2.join();
    return value;
}
```

```compare
leftLabel: Rust
rightLabel: C++
rows:
- label: スレッド安全性の表現
  left: Send / Sync トレイトで型に刻まれる
  right: ドキュメント上の約束
- label: 共有所有（複数スレッド）
  left: Arc<T>
  right: shared_ptr<T>（カウントはアトミック）
- label: 排他制御
  left: Mutex<T>（中身へのアクセスが型で縛られる）
  right: mutex + lock_guard（対応付けは規約）
```

## 間違えやすいポイント

- Arc<RefCell<T>> はSyncでない。Arcで包んでも中身の競合は防げない。Arc<Mutex<T>> にする。
- MutexGuard は Send ではない（標準ライブラリ）。ロックしたまま別スレッドへ渡せない。
- 生ポインタは Send でも Sync でもない。unsafe impl で主張する場合は自分で安全性を保証する。
