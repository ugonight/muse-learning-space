---
id: '22'
groupId: azure-az-900-g2
title: 主要コンピューティング・ネットワークサービス
summary: VM / App Service / Functions / AKS / ACI と、VNet / NSG / VPN Gateway / ExpressRoute / Load Balancer。
tags:
- AZ-900
- アーキテクチャ
- コンピューティング
- ネットワーク
- Azure Virtual Desktop
- VNetピアリング
- プライベートエンドポイント
sortOrder: 5
subcategory: コンピューティングとネットワークサービス
---

## 解説

コンピューティング：VM（IaaS）、App Service（Webアプリ向けPaaS）、Azure Functions（イベント駆動サーバーレス）、AKS（マネージドKubernetes）、ACI（単一コンテナを素早く実行）、仮想マシンスケールセット（VMを自動増減）。

ネットワーク：仮想ネットワーク（VNet）が土台。NSGはサブネット／NIC単位のファイアウォール規則。VPN Gatewayはインターネット経由の暗号化接続、ExpressRouteは専用線接続。Azure Load BalancerはL4、Application GatewayはL7（HTTP）でWAFも付けられます。Azure DNSは名前解決のホスティングです。

```text title="図解：要件からの選び方"
要件 → サービス
OSごと制御したい        → VM
Webアプリをすぐ公開     → App Service
イベントで短い処理      → Functions
コンテナを本格運用      → AKS
専用線でオンプレ接続    → ExpressRoute
インターネット経由暗号化→ VPN Gateway
```

## 間違えやすいポイント

- ExpressRouteはインターネットを通らない専用線（VPNとの最大の違い）。Load Balancer（L4）とApplication Gateway（L7）の層を混同しない。

## 追加：Azure Virtual Desktop

Azure Virtual Desktopは、WindowsデスクトップやアプリケーションをAzureから配信する仮想デスクトップサービスです。利用者はどこからでも自分のデスクトップ環境に接続でき、リモートワークやBYODの基盤になります。

特徴は、Windows 11/10 Enterpriseのマルチセッション（1台のVMを複数ユーザーで共有）に対応し、コストを抑えられることです。接続ブローカーなどの管理基盤（コントロールプレーン）はMicrosoftが運用し、セッションホストのVMやユーザープロファイル（FSLogixでAzure Filesなどに保存）は利用者が管理します。

## 追加：VNetピアリング（何と何をつなぐか）

VNetピアリングは、2つの仮想ネットワーク（VNet）同士をAzureのバックボーン経由で接続し、プライベートIPアドレスで低遅延に通信させる仕組みです。同じリージョン内でもリージョン間（グローバルピアリング）でも使えます。

注意点は推移的でないことです。VNet AとB、BとCがピアリングされていても、AとCは直接通信できません。全てをつなぐには各ペアのピアリングか、ハブVNetを中心にしたハブアンドスポーク構成（ゲートウェイ経由の推移）が必要です。

## 接続サービスの見分け方（何と何をつなぐか）

- VNetピアリング：VNet ↔ VNet（Azure内同士、プライベートIP通信）
- VPN Gateway：VNet ↔ オンプレミス（インターネット経由の暗号化トンネル）
- ExpressRoute：VNet ↔ オンプレミス（専用線、インターネットを経由しない）
- プライベートエンドポイント：VNet内のリソース → PaaSサービス（プライベートIPで接続）

## 追加：プライベートエンドポイント（Private Link）

プライベートエンドポイントは、Azure StorageやAzure SQL DatabaseなどのPaaSサービスに、VNet内のプライベートIPアドレスで接続できるようにする仕組みです（Azure Private Link）。通信はパブリックインターネットを経由せず、サービス側のパブリックアクセスを無効化すれば、VNet内からだけアクセスさせる構成にできます。名前解決はプライベートDNSゾーンと連携します。

似た機能にサービスエンドポイントがありますが、こちらは宛先がサービスの**パブリックIP**のままで、経路をAzureバックボーンに寄せてVNetからのアクセスだけを許可する方式です。「プライベートIPで接続する」ならプライベートエンドポイントです。

## 追加：サブネットとAzure DNS

サブネットは、VNetのIPアドレス空間を小さな区画に分割し、Web層・DB層のようにリソースをグループ化して配置するための単位です。NSGをサブネット単位で適用するなど、通信制御の単位にもなります。VNet同士をつなぐピアリング、名前解決のDNS、専用線のExpressRouteとは役割が違います。

Azure DNSは、ドメインのDNSゾーンとレコードをAzure上でホストし、名前解決を提供するマネージドDNSサービスです。インターネット向けのパブリックDNSと、VNet内向けのプライベートDNSゾーンの両方があります。VMへのプライベートIP割り当て、通信の暗号化、HTTPS証明書の発行とは別の役割です。
