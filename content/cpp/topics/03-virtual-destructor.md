---
id: '29'
groupId: cpp-g3
title: "仮想デストラクタ"
summary: "基底ポインタ経由で派生オブジェクトを delete するなら、基底のデストラクタを virtual にする。"
tags:
- "仮想関数"
- "デストラクタ"
- "多態性"
- "delete"
sortOrder: 3
---

## 解説

判断基準は「基底ポインタ経由で delete される可能性があるか」です。可能性があるなら基底クラスのデストラクタを `virtual` にします。そうすれば派生→基底の順にデストラクタが呼ばれます。

仮想でない基底ポインタで派生オブジェクトを delete すると、標準上は未定義動作です。実務上は派生のデストラクタが呼ばれず、リソースが漏れることが多いです。

逆に基底経由で消さない設計なら、デストラクタを protected かつ非仮想にして、誤った delete をコンパイル時に防ぐ方法もあります。

```cpp title="基底ポインタ経由の delete"
struct Base {
    virtual ~Base() = default;
};
struct Derived : Base {
    ~Derived() override { /* 後片付け */ }
};

Base* p = new Derived;
delete p;  // Derived → Base の順に呼ばれる
```

## 間違えやすいポイント

- 仮想関数を持つクラスは、たいてい仮想デストラクタも必要です。QtのQObjectは仮想デストラクタを持つため、QObject* 経由の delete は安全です。
