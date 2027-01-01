---
id: '25'
groupId: azure-az-900-g2
title: ストレージサービスと冗長性（LRS・ZRS・GRS・GZRS）
summary: Blob / Files / Queue / Table / Disk と、コピーをどこまで離すかで決まる冗長性オプション。
tags:
- AZ-900
- アーキテクチャ
- ストレージ
- Azure Data Box
sortOrder: 6
subcategory: ストレージサービス
---

## 解説

ストレージアカウント配下に Blob（オブジェクト）、Azure Files（SMB/NFS共有）、Queue（メッセージ）、Table（NoSQLキー値）があります。マネージドディスクはVM用です。アクセス層は Hot / Cool / Cold / Archive で、保存が安いほど取り出しが高く遅くなります。

冗長性：LRSは同一データセンター内3コピー、ZRSは同一リージョンの3ゾーン、GRSはペアリージョンへ非同期コピー、GZRSはゾーン冗長＋ペアリージョン。RA-GRS / RA-GZRS はセカンダリの読み取りも可能です。

```text title="図解：冗長性の範囲とコスト"
守れる障害範囲  小 ─────────────→ 大
LRS        ZRS         GRS / GZRS
同一DC内   3ゾーン     ペアリージョンまで
安い       中          高い
```

## 間違えやすいポイント

- GRSのセカンダリは通常読み取れない（読めるのはRA-付き）。Archive層は取り出しに時間がかかる（即時アクセス不可）。

## 追加：Azure Data Box（大量データのオフライン移行）

Azure Data Boxは、Microsoftから物理デバイスを配送してもらい、手元でデータをコピーして返送するとAzureへ取り込まれる、オフラインのデータ移行サービスです。Data Boxデバイスは約80TBの利用可能容量があり、より小さいData Box Disk、ペタバイト級のData Box Heavyもあります。

ネットワーク帯域が細い、移行量が数十TB以上ある、セキュリティ上の理由でネットワーク転送できない、といった場合に選びます。転送中もデバイスは暗号化されています。

## データ移行・同期ツールの使い分け

- Azure Data Box：物理デバイスの配送で大量データをオフライン移行
- AzCopy：コマンドラインでオンラインコピー（Blob/Files間の移行やアップロード）
- Azure Storage Explorer：GUIでストレージを閲覧・アップロード・ダウンロード
- Azure File Sync：オンプレミスのファイルサーバーとAzure Filesを同期し、よく使うファイルをローカルにキャッシュ
