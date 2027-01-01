---
id: '8'
groupId: rust-g6
title: ?演算子とpanicの違い
summary: ?は失敗を呼び出し元へ伝える通常の制御フロー、unwrap()は失敗したらpanic。C++の例外に近いのはunwrap()のほう。
tags:
- エラー処理
- Result
- 実行時
sortOrder: 8
---

## ?は早期リターンの短縮形

`Result` に対する `?` は、成功（`Ok`）なら中身を取り出し、失敗（`Err`）ならエラーを持って関数から早期リターンします。エラー型が戻り値の型と違う場合は、`From` トレイトによる変換が自動で行われます。`Option` に対しても使え、`None` なら早期リターンします。

一方 `unwrap()` / `expect()` は、失敗したらその場でpanicします。回復可能な失敗には `?`、プログラムの前提が崩れた場合（バグ）にだけ `unwrap()` を使うのが基本です。

```diagram
caption: '? のフロー：Okなら値を取り出して継続、Errなら変換して早期リターン。'
nodes:
- label: Result
  sub: '? 演算子'
- label: Ok(v)
  sub: 値を取り出して継続
  tone: ok
- label: Err(e)
  sub: From変換して早期リターン
  tone: accent
arrows:
- →
- ／
```

```rust title="mainがResultを返す例" caption="parse の失敗は Result という通常の戻り値で表されます。panicになるのは unwrap() を使った場合です。"
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let n: i32 = "42".parse()?;
    println!("{}", n + 1); // 43

    let m: i32 = "x".parse()?; // Err なのでここで早期リターン
    println!("{}", m + 1); // 到達しない

    Ok(())
}
// 標準エラー出力: Error: ParseIntError { kind: InvalidDigit }
// 終了コード 1。panic はしていない
```

```cpp title="C++：std::stoi は例外を投げる"
#include <iostream>
#include <string>

int main() {
    try {
        int n = std::stoi("42");
        std::cout << n + 1 << "\n"; // 43
        int m = std::stoi("x");     // std::invalid_argument を投げる
        std::cout << m + 1 << "\n";
    } catch (const std::exception& e) {
        std::cerr << "Error: " << e.what() << "\n";
        return 1;
    }
    return 0;
}
```

```compare
leftLabel: Rust
rightLabel: C++
rows:
- label: 失敗の伝え方
  left: Result<T, E> を戻り値で返す。? で伝播
  right: 例外を投げる。try/catch で受ける
- label: 変換
  left: '? が From でエラー型を自動変換'
  right: catch の型で振り分け
- label: 異常終了
  left: unwrap() / expect() でpanic
  right: 未捕捉例外で std::terminate
- label: 見落とし防止
  left: Resultを無視すると警告が出る
  right: 例外は宣言なしに飛びうる
```

## 間違えやすいポイント

- ? は Result / Option を返す関数の中でしか使えない。main でも戻り値を Result にすれば使える。
- エラー型の変換には From 実装が必要。Box<dyn Error> は多くのエラーを吸収できる。
- 「とりあえず unwrap()」はpanicの温床。失敗がありうる場所では ? か match で処理する。
