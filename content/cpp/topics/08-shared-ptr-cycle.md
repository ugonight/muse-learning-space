---
id: '34'
groupId: cpp-g2
title: "shared_ptrの循環参照とweak_ptr"
summary: "shared_ptr同士が循環すると参照カウントが0にならずリークする。片方向をweak_ptrにする。"
tags:
- "shared_ptr"
- "weak_ptr"
- "循環参照"
- "リーク"
sortOrder: 8
---

## 解説

`std::shared_ptr` は参照カウントが0になって初めて対象を破棄します。2つのオブジェクトが shared_ptr で互いを指し合うと、外からの参照をすべて切っても互いのカウントが1ずつ残り、どちらも破棄されません。

対策は所有の向きを一方通行にすることです。所有しない側を `std::weak_ptr` にするとカウントは増えません。使うときは `lock()` で生存確認し、生きていれば shared_ptr を得て使います。親→子は shared_ptr、子→親は weak_ptr が典型です。

Rustの Rc + Weak と同じ構図です。

```cpp title="片方向をweak_ptrにする"
#include <memory>

struct Node {
    std::shared_ptr<Node> next;
    std::weak_ptr<Node> prev;  // 所有しない側は weak_ptr
};

// 使うとき
// if (auto p = node->prev.lock()) { /* p を使う */ }
```

## 間違えやすいポイント

- weak_ptr から直接 -> でアクセスはできません。lock() の結果が空（expired）でないことを確認してから使います。
