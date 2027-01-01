---
id: '27'
groupId: cpp-g1
title: "初期化リストとコンストラクタ選択"
summary: "波括弧初期化では initializer_list を取るコンストラクタが優先される。vector{5} は値5が1個、vector(5) は要素数5。"
tags:
- "初期化"
- "initializer_list"
- "vector"
- "コンストラクタ"
sortOrder: 1
---

## 解説

判断基準は括弧の形です。`std::vector<int> a{5};` は `std::initializer_list<int>` を取るコンストラクタが優先され、「値5を1個持つvector」になります。一方 `std::vector<int> b(5);` は通常のコンストラクタで「要素数5、各要素は0初期化」です。

`vector<int>{5, 5}` なら値5が2個、`vector<int>(5, 5)` なら値5が5個です。要素数を指定したいときは丸括弧、要素を並べたいときは波括弧、と使い分けます。

なお波括弧初期化には、doubleからintへのような縮小変換をコンパイルエラーにする利点もあります。

```cpp title="波括弧と丸括弧の違い"
#include <vector>

std::vector<int> a{5};     // 要素数1、値は {5}
std::vector<int> b(5);     // 要素数5、値は {0,0,0,0,0}
std::vector<int> c{5, 5};  // 要素数2、値は {5,5}
std::vector<int> d(5, 5);  // 要素数5、値は {5,5,5,5,5}
```

## 間違えやすいポイント

- auto x{5}; は int になります（C++17以降）。auto x = {5}; は initializer_list<int> になる点も混同しやすいところです。
