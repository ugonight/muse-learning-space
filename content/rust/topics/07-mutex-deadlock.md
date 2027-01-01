---
id: '7'
groupId: rust-g5
title: Mutexの再帰ロックとデッドロック
summary: 標準のMutexは再帰ロックに対応していない。同じスレッドで2回目の lock() をするとpanicではなく永遠に止まる。
tags:
- 並行処理
- Mutex
- 実行時
sortOrder: 7
---

## 自分が解放するのを自分で待つ

`lock()` で得たガード（`MutexGuard`）を持ったまま、同じスレッドで再度 `lock()` すると、自分が解放するのを自分で待ち続ける形になり、デッドロックします。panicにはならず、ただ止まります。

panicになるのは別の場面です。ロック保持中にスレッドがpanicするとMutexは「毒入り（poisoned）」状態になり、次に `lock()` すると `Err` が返ります。それを `unwrap()` するとpanicします。

```diagram
caption: ガード保持中の再ロックは、自分自身への待ちでデッドロックする。
nodes:
- label: lock() 取得
  sub: ガード保持中
- label: 再び lock()
  sub: 自分の解放を待つ
  tone: ng
- label: デッドロック
  sub: 誰も進めない
  tone: ng
arrows:
- →
- →
```

```rust title="デッドロックする例と対策" caption="ロック中に別の関数を呼ぶときは、その関数が同じMutexをロックしないか注意が必要です。"
use std::sync::Mutex;

fn main() {
    let m = Mutex::new(0);

    {
        let mut guard = m.lock().unwrap();
        *guard += 1;
    } // ガードのスコープを短くして、ここで解放する

    // 解放後なら再度 lock できる
    let mut guard = m.lock().unwrap();
    *guard += 1;
    println!("{}", guard); // 2

    // 注意：ガードを持ったまま m.lock() するとデッドロック（止まる）
    // let _again = m.lock().unwrap();
}
```

```cpp title="C++：recursive_mutex が別にある" caption="Rustの標準ライブラリには再帰Mutexがありません。再帰が必要なら設計を見直すか、外部クレートを使います。"
#include <mutex>

int main() {
    std::recursive_mutex m;
    m.lock();
    m.lock(); // 同じスレッドなら再ロックできる
    m.unlock();
    m.unlock();
    // std::mutex で同じことをすると未定義動作
    return 0;
}
```

```compare
leftLabel: Rust
rightLabel: C++
rows:
- label: 再ロック
  left: デッドロック（止まる）
  right: std::mutex は未定義動作。recursive_mutex は可能
- label: ロック中のpanic/例外
  left: poisoned になり lock() が Err を返す
  right: lock_guard のデストラクタで解放される
- label: データとの対応
  left: Mutex<T> がデータを内包し、ガード経由でのみ触れる
  right: mutexとデータは別々。対応は規約
```

## 間違えやすいポイント

- デッドロックはpanicではないので、エラーメッセージなしに止まる。まずガードの生存範囲を疑う。
- 複数のMutexをロックする場合は、順序を全スレッドで統一しないと循環待ちになる。
- lock().unwrap() のpanicは poisoned が原因のことが多い。根本原因は先にpanicしたスレッド側。
