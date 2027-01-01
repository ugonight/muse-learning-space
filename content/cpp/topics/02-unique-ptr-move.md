---
id: '28'
groupId: cpp-g2
title: "unique_ptrとムーブ後の状態"
summary: "std::moveは右辺値へのキャスト。unique_ptrはムーブ後にnullptrになることが仕様で保証される。"
tags:
- "unique_ptr"
- "ムーブ"
- "所有権"
- "std::move"
sortOrder: 2
---

## 解説

`std::move` 自体は何も移動しません。左辺値を右辺値へキャストして、ムーブコンストラクタ／ムーブ代入が選ばれるようにするだけです。実際に所有権を移すのは受け側の処理です。

一般にムーブ後のオブジェクトは「有効だが状態は未規定」で、再代入や破棄はできても値を当てにはできません。ただし `std::unique_ptr` は仕様でムーブ後に `nullptr` になることが保証されています。`std::shared_ptr` もムーブ後は空になります。

Rustではムーブ後に変数を使うとコンパイルエラーになりますが、C++では変数は残るため、型ごとの保証を確認する必要があります。

```cpp title="unique_ptrのムーブ"
#include <memory>

auto p = std::make_unique<int>(42);
auto q = std::move(p);
// p == nullptr が保証される。所有権は q にある
```

## 間違えやすいポイント

- ムーブ後の std::string や std::vector の中身（サイズや要素）は当てにしないこと。有効な状態ではあるので、clear() や再代入して使い回すことはできます。
