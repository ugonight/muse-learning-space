---
id: '35'
groupId: cpp-g5
title: "QtのQObject親子関係と所有権"
summary: "QObjectの親子関係は所有関係を兼ね、親が破棄されると子も一緒に破棄される。"
tags:
- "Qt"
- "QObject"
- "所有権"
- "delete"
- "ウィジェット"
sortOrder: 9
---

## 解説

Qtでは `QObject` の親子関係が所有関係を兼ねています。親を指定して作った子オブジェクトは、親が破棄されるときに一緒に破棄されます。だから親付きで new したウィジェットを自分で delete する必要はなく、二重解放になります。

子を先に delete した場合は、親の子リストから自動で外れるので安全です。危険なのは、子をスタックに置き、親の方が先に破棄される順序です。親がスタック上の子を delete しようとして壊れます。

イベントループの中で安全に破棄したい場合は `deleteLater()` を使います。

```cpp title="親の破棄で子も破棄される"
#include <QPushButton>
#include <QWidget>

auto* parent = new QWidget;
auto* button = new QPushButton("OK", parent);
delete parent;  // button も一緒に破棄される
// delete button; は二重解放なので書かない
```

## 間違えやすいポイント

- 親のないトップレベルウィジェットは自分で管理が必要です。スタックに置くか、unique_ptr で保持します。レイアウトに追加したウィジェットは、レイアウト先のウィジェットが親に再設定されます。
