---
id: '26'
groupId: azure-az-900-g3
title: ガバナンス・デプロイ・監視ツール
summary: Azure Policy、リソースロック、ARM/Bicep、Azure Monitor、Advisor、Service Healthの役割分担。
tags:
- AZ-900
- 管理とガバナンス
- ガバナンス
- 監視
- Microsoft Purview
sortOrder: 9
subcategory: ガバナンスとコンプライアンス／リソースの管理とデプロイ／監視ツール
---

## 解説

Azure Policyは『特定リージョン以外への作成を禁止』などリソースの状態をルールで強制・監査します。リソースロックは削除防止（CanNotDelete）と読み取り専用（ReadOnly）。Microsoft Purviewはデータガバナンス、Service Trust Portalはコンプライアンス文書の入口です。

管理・デプロイ：Azure Portal（GUI）、Azure CLI / PowerShell（コマンド）、ARMテンプレート / Bicep（IaC、宣言型）、Azure Arc（オンプレや他クラウドをAzure管理下に）。

監視：Azure Monitor（メトリクスとログの収集・分析・アラート）、Log Analytics、Application Insights（アプリ性能）、Azure Advisor（コスト・セキュリティ・信頼性などの推奨事項）、Azure Service Health（Azure側の障害やメンテナンス情報）。

```text title="図解：ツールの役割早見表"
ルールを強制   → Azure Policy
誤削除を防ぐ   → リソースロック
コードで構築   → ARM / Bicep (IaC)
外部も一元管理 → Azure Arc
数値とログ     → Azure Monitor
改善の提案     → Azure Advisor
Azure側の障害  → Service Health
```

## 間違えやすいポイント

- Advisorは『提案』、Monitorは『観測』、Service Healthは『Azure側の状態』。Policyは権限ではなくリソース状態の統制。

## 追加：Microsoft Purview（データガバナンスとコンプライアンス）

Microsoft Purviewは、組織のデータを把握・管理・保護するためのデータガバナンスとコンプライアンスのプラットフォームです。データマップとカタログで「どこにどんなデータがあるか」を可視化し、秘密度ラベルによる分類・保護、データ損失防止（DLP）、インサイダーリスク管理、eDiscovery、監査などを提供します。

Azure Policyが「リソースの設定を統制する」のに対し、Purviewは「データそのものの所在・分類・利用を統制する」ものです。コンプライアンスマネージャーで規制要件への対応状況を評価する機能も含まれます。

## ガバナンス系サービスの見分け方

- Microsoft Purview：データのカタログ化・分類・保護、DLP、コンプライアンス評価
- Azure Policy：リソースの設定ルールを強制・監査する
- Microsoft Defender for Cloud：セキュリティ態勢の評価と脅威保護
- Service Trust Portal：Microsoftのコンプライアンス文書・監査レポートの入手先

## 追加：Azure Resource Manager（ARM）自体の役割

Azure Resource Manager（ARM）は、Azureリソースの作成・更新・削除を受け付ける、デプロイと管理の基盤サービスです。Azure Portal、CLI、PowerShell、ARMテンプレート／Bicepなど、どの操作手段を使っても、最終的にはARMがリクエストを処理します。操作手段が違っても、裏側の受け付け口はARMに集約されます。

ARMテンプレートはARMへ渡す宣言型の定義ファイルであり、ARM自体はその受け付け・実行基盤です。監視はAzure Monitor、サインインとMFAはMicrosoft Entra ID、データの複製はストレージの冗長性の役割で、ARMとは別です。

## 追加：Application Insights（自分のアプリの中身を見る）

Application Insightsは、開発したWebアプリケーションの応答時間、例外、依存関係の呼び出し状況、利用状況を監視するAzure Monitorの機能です。「自分のアプリの中身」を見るのがApplication Insightsです。

似たサービスとの区別が問われます。Azure Service HealthはAzure側の障害やメンテナンスの通知、Azure Advisorはコストやセキュリティなどの推奨事項、Microsoft Defender for Cloudはセキュリティ態勢の評価と脅威保護です。

## 追加：Cloud Shell・CLI・PowerShell

Azure Cloud Shellは、ブラウザ上で使えるシェル環境で、Azure CLI（Bash）とAzure PowerShellの両方があらかじめ用意され、サインイン済みの状態で使えます。自分のPCにインストールして使うのがAzure CLIやAzure PowerShell単体で、GUIで操作するWebポータルはAzure Portalです。「インストール不要でブラウザから」がCloud Shellの特徴です。

## 追加：Log Analytics（ログをクエリで分析する）

Log Analyticsは、Azure Monitorで収集したログデータを、Kustoクエリ言語（KQL）のクエリを使って検索・集計・分析するためのツールです。Application Insightsはアプリのパフォーマンス監視、Azure Service HealthはAzure側の障害通知、Azure Advisorは推奨事項の提示です。「ログをクエリで掘る」のがLog Analyticsです。

## 追加：Azure Arc（Azureの外をAzureの管理下に）

Azure Arcは、オンプレミスや他クラウドにあるサーバー、Kubernetesクラスター、データベースなどをAzureへ接続し、Azure Policyや監視などの管理を一元的に適用できるようにする仕組みです。リソースの作成・更新・削除を受け付ける基盤はARM、データを物理デバイスで移行するのはData Box、仮想ネットワーク同士のプライベート接続はピアリングです。「Azureの外にあるものをAzureの管理下に入れる」のがArcです。
