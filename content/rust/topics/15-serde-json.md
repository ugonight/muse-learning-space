---
id: '15'
groupId: rust-g7
title: serdeでJSONを扱う
summary: JSON対応は標準ライブラリになく、serde + serde_json がデファクトスタンダード。deriveで Serialize / Deserialize を付ける。
tags:
- 基本編
- クレート
sortOrder: 15
---

## serdeは「変換の枠組み」、形式は別クレート

Rustの標準ライブラリにはJSONの読み書きがありません。デファクトスタンダードは `serde` で、これは「構造体⇔データ形式」の変換の枠組みを提供し、実際の形式（JSON、TOML、YAMLなど）は `serde_json` のような形式別クレートが担当します。

構造体に `#[derive(Serialize, Deserialize)]` を付けると変換コードが自動生成されます。deriveを使うには `Cargo.toml` で `serde` の `derive` フィーチャを有効にする必要があります。

```diagram
caption: Serialize で構造体→JSON文字列、Deserialize でJSON文字列→構造体。形式の担当は serde_json。
nodes:
- label: 構造体
  sub: Serialize
- label: serde_json
  sub: 形式の担当
  tone: accent
- label: JSON文字列
  sub: Deserialize で戻す
arrows:
- →
- ⇄
```

```toml title="Cargo.toml" caption="features = [\"derive\"] を忘れると derive マクロが使えません。"
[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

```rust title="構造体とJSONの相互変換" caption="型が合わないJSON（ageが文字列など）では from_str が Err を返します。"
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct User {
    name: String,
    age: u32,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let user = User {
        name: "Aki".to_string(),
        age: 30,
    };

    // 構造体 -> JSON文字列
    let json = serde_json::to_string(&user)?;
    println!("{}", json); // {"name":"Aki","age":30}

    // JSON文字列 -> 構造体
    let parsed: User = serde_json::from_str(&json)?;
    println!("{:?}", parsed); // User { name: "Aki", age: 30 }

    Ok(())
}
```

## 属性で調整できること

- `#[serde(rename_all = "camelCase")]`：フィールド名をcamelCaseのキーに対応させる。
- `#[serde(default)]`：キーが無いときにデフォルト値で補う。
- `#[serde(skip)]`：そのフィールドを変換対象から外す。
- 未知のキーはデフォルトでは無視される。厳しくしたいときは `#[serde(deny_unknown_fields)]`。

```cpp title="C++：標準にJSONはなく、ライブラリ任せ" caption="C++も標準ライブラリにJSONはなく、nlohmann/json などが定番です。ただし型付き構造体への自動変換はRustのderiveほど標準化されていません。"
#include <iostream>
#include <nlohmann/json.hpp> // 外部ライブラリ

int main() {
    nlohmann::json j;
    j["name"] = "Aki";
    j["age"] = 30;
    std::cout << j.dump() << "\n"; // {"age":30,"name":"Aki"}

    auto parsed = nlohmann::json::parse(R"({"name":"Ren","age":25})");
    std::cout << parsed["name"].get<std::string>() << "\n"; // Ren
}
```

```compare
leftLabel: Rust (serde)
rightLabel: C++
rows:
- label: 標準ライブラリ
  left: JSONなし。serde が事実上の標準
  right: JSONなし。nlohmann/json 等が定番
- label: 構造体との対応
  left: deriveで自動生成。型検査が効く
  right: マクロや手書きの変換が中心
- label: 形式の切り替え
  left: serde_json / toml 等を差し替えるだけ
  right: ライブラリごとに書き方が違う
```

## 間違えやすいポイント

- serde の derive フィーチャを有効にしないと #[derive(Serialize)] が使えない。
- フィールド名がそのままJSONのキーになる。命名規則が違うAPIでは rename_all が必要。
- 型が決まっていないJSONを扱うときは serde_json::Value を使う。
