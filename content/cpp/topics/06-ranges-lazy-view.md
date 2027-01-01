---
id: '32'
groupId: cpp-g4
title: "rangesのviewと遅延評価"
summary: "viewは要素を取り出すときに初めて変換が走る遅延評価。元のコンテナの寿命にも注意。"
tags:
- "ranges"
- "C++20"
- "view"
- "遅延評価"
sortOrder: 6
---

## 解説

C++20の ranges の view は遅延評価です。`numbers | std::views::transform(f)` と書いても、その時点では f は1回も呼ばれません。要素を走査して取り出すときに初めて変換が実行されます。Rustのイテレータと同じ感覚です。

裏を返すと、走査するたびに再計算されますし、元のコンテナが先に破棄されると view は宙ぶらりんになります（ダングリング）。実体が欲しいときは C++23 の `std::ranges::to<std::vector>()` などでコンテナへ変換します。

```cpp title="transform viewの遅延評価"
#include <ranges>
#include <vector>

std::vector<int> numbers{1, 2, 3};
auto view = numbers | std::views::transform(
    [](int n) { return n * 2; });
// ここではまだ何も計算されていない
for (int n : view) { /* ここで変換が走る */ }
```

## 間違えやすいポイント

- 一時オブジェクトから作ったviewを保持すると、元が消えてダングリングになることがあります。viewを返す関数では特に注意します。
