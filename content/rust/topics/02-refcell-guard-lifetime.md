---
id: '2'
groupId: rust-g3
title: RefCellのガードの生存期間
summary: borrow_mut() のガード（RefMut）は最後の使用ではなくスコープの終わりまで生きる。早く終わらせるには drop() かブロックで囲む。
tags:
- RefCell
- 借用
- 実行時
sortOrder: 2
---

## ガードは「借用中の札」

`borrow()` や `borrow_mut()` が返すガード（`Ref<T>` / `RefMut<T>`）は、借用中であることを示す札のようなものです。ガードが `drop` されるまで借用は続き、その間に再度 `borrow_mut()` すると実行時にpanicします。

重要なのは、ガードが「最後に使った場所」ではなく**スコープを抜ける時点**まで生きることです。ガードには `drop` 時に借用フラグを戻すという副作用があるため、コンパイラは最後の使用をもって早めに終わらせることができません。

```diagram
caption: RefMutガードは drop(a) かスコープ終了まで借用フラグを保持し続ける。
nodes:
- label: borrow_mut()
  sub: RefMutガード取得
- label: ガード生存中
  sub: 借用フラグ ON
  tone: ng
- label: drop(a) / スコープ終了
  sub: 借用フラグ OFF
  tone: ok
arrows:
- →
- →
```

```rust title="panicする例と直し方" caption="a を使う処理をブロック { } で囲んでスコープを短くする方法でも同じです。"
use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    let x = Rc::new(RefCell::new(1));
    let y = Rc::clone(&x);

    let mut a = x.borrow_mut();
    *a += 1;

    // a はまだ生きているので、ここで panic する
    // *y.borrow_mut() += 10;

    drop(a); // 明示的にガードを終わらせる
    *y.borrow_mut() += 10;

    println!("{}", x.borrow()); // 12
}
```

## panicを避けたいときは try_borrow_mut

借用できるかどうか分からない場面では、失敗を `Result` で返す `try_borrow()` / `try_borrow_mut()` を使うとpanicを避けられます。借用中なら `Err(BorrowError)` / `Err(BorrowMutError)` が返ります。

```cpp title="C++：実行時検査はない" caption="C++にはRefCellのような実行時の借用検査がなく、別名参照（aliasing）は自己責任です。"
int main() {
    int value = 1;
    int& a = value;
    int& b = value; // 同じ対象への可変参照が2つあってもコンパイルできる
    a += 1;
    b += 10;        // 検査なし。競合は利用者の責任
    return value;   // 12
}
```

```compare
leftLabel: Rust (RefCell)
rightLabel: C++
rows:
- label: 借用ルールの検査
  left: 実行時。違反するとpanic
  right: なし（未定義動作になりうる）
- label: 失敗を値で受ける
  left: try_borrow_mut() → Result
  right: 対応なし
- label: ガードの終了
  left: drop() / スコープ終了で明示的に管理
  right: 参照の寿命はスコープ任せ
```

## 間違えやすいポイント

- 「aをもう使っていないから大丈夫」は通用しない。ガードはスコープ終了まで生きる。
- borrow() のガード（不変借用）が生きている間も borrow_mut() はpanicする。
- 一時的なガードは文の終わりで解放される。let で束縛したときだけ長生きする。
