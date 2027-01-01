---
id: '33'
groupId: cpp-g1
title: "範囲forと構造化束縛のコピー"
summary: "auto [k, v] は要素のコピー。書き換えは auto&、読み取りは const auto& が基本形。"
tags:
- "範囲for"
- "構造化束縛"
- "auto"
- "map"
- "コピー"
sortOrder: 7
---

## 解説

`for (auto [key, value] : m)` は、要素 `std::pair<const std::string, int>` のコピーを構造化束縛で分解しています。そのため value を書き換えても元の map には届きません。

使い分けは、書き換えたいなら `auto& [key, value]`、読むだけならコピーを避ける `const auto& [key, value]` です。map のキーは const なので、参照で受けてもキーは変更できません。

重い型の要素を auto で受けると、意図しないコピーが毎回発生します。

```cpp title="参照で受ける基本形"
#include <map>
#include <string>

std::map<std::string, int> m{{"a", 1}, {"b", 2}};
for (auto& [key, value] : m) {
    value += 1;  // 元の m が変わる
}
for (const auto& [key, value] : m) {
    // 読むだけならコピーなし
}
```

## 間違えやすいポイント

- vector<bool> の要素はプロキシオブジェクトを返すため、auto& では受け取れません。auto で受ける必要があります。
