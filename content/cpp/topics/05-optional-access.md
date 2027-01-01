---
id: '31'
groupId: cpp-g4
title: "optionalの空アクセス"
summary: "value()は空なら例外、value_orは代替値、*や->はチェックなしで空だと未定義動作。"
tags:
- "optional"
- "C++17"
- "例外"
- "未定義動作"
sortOrder: 5
---

## 解説

判断基準は「チェック付きかどうか」です。`value()` は空なら `std::bad_optional_access` 例外を投げます。`value_or(x)` は空なら代替値xを返します。一方 `operator*` と `operator->` はチェックなしで、空の optional に使うと未定義動作です。

存在確認は `has_value()` または `if (opt)` で行います。C++23では `transform` / `and_then` / `or_else` というモナド的操作も使えます。

Rustの `Option::unwrap` は空だとパニックしますが、C++では演算子の方が素通しなのが逆に注意点です。

```cpp title="3つのアクセス方法の違い"
#include <optional>

std::optional<int> x;        // 空
auto a = x.value_or(10);     // 10
auto b = x.value();          // bad_optional_access 例外
auto c = *x;                 // 未定義動作
```

## 間違えやすいポイント

- value_or は引数を常に評価します。重い計算や副作用がある場合は、if で分岐するか or_else を検討します。
