---
id: '21'
groupId: azure-az-900-g1
title: IaaS・PaaS・SaaSの見分け方
summary: 仮想マシン=IaaS、App Service / Azure SQL Database=PaaS、Microsoft 365=SaaS。管理範囲で判断する。
tags:
- AZ-900
- クラウドの概念
- サービスモデル
sortOrder: 2
subcategory: クラウドサービスの種類
---

## 解説

IaaSは仮想マシンや仮想ネットワークなど基盤を借り、OS以上を利用者が管理します。PaaSはアプリ実行基盤まで提供され、利用者はアプリとデータに集中します。SaaSは完成したアプリそのものを使います。

サーバーレス（Azure Functionsなど）はPaaSの一形態として扱われ、実行された分だけ課金され、インフラ管理がほぼ不要です。

```text title="図解：管理範囲のグラデーション"
利用者の管理範囲  大 ───────────────→ 小
IaaS          PaaS          SaaS
VM            App Service   Microsoft 365
OSを自分で    アプリだけ    使うだけ
```

## 間違えやすいポイント

- Azure SQL DatabaseはPaaS（VM上のSQL ServerはIaaS）。『サーバーが見えない＝SaaS』ではない。Functionsはサーバーレス／PaaS寄り。
