---
id: '24'
groupId: azure-az-900-g2
title: ID・アクセス・セキュリティ（Entra ID・RBAC・Zero Trust）
summary: 認証はMicrosoft Entra ID、認可はRBAC。条件付きアクセスとMFA、多層防御、Zero Trustの考え方。
tags:
- AZ-900
- アーキテクチャ
- セキュリティ
- Entra Domain Services
- 外部ID
- Defender for Cloud
sortOrder: 7
subcategory: ID、アクセス、セキュリティ
---

## 解説

Microsoft Entra ID（旧Azure AD）はID管理と認証の基盤で、SSOやMFA（多要素認証）を提供します。条件付きアクセスは場所・デバイス・リスクなどの条件でアクセスを許可／ブロック／MFA要求します。

RBACは『誰が・何を・どのスコープで』できるかをロールで割り当てる認可の仕組みです。Zero Trustは『決して信頼せず、常に検証する』原則。多層防御は物理からデータまで層ごとに守ります。Microsoft Defender for Cloudはセキュリティ態勢の評価と脅威保護、Microsoft SentinelはSIEM/SOARです。

```text title="図解：認証と認可の分担"
認証 (あなたは誰か)  → Entra ID / MFA
認可 (何ができるか)  → RBAC (ロール×スコープ)
条件で絞る           → 条件付きアクセス
原則                 → Zero Trust: 常に検証
```

## 間違えやすいポイント

- RBACは『何ができるか』、Azure Policyは『何をしてはいけないか（リソースの状態）』。Entra IDとActive Directory（オンプレ）は別物。

## 追加：Microsoft Entra Domain Services

Microsoft Entra Domain Servicesは、ドメイン参加・グループポリシー・LDAP・Kerberos/NTLM認証といった従来のドメインサービスを、ドメインコントローラーを自分で運用せずに使えるマネージドサービスです。

Microsoft Entra ID自体はモダンな認証（OAuth、SAMLなど）中心で、LDAPやKerberosを前提とするレガシーアプリにはそのまま対応できません。オンプレミスのActive Directoryに依存したアプリをAzureへ移行する際の受け皿として使います。オンプレミスのAD DSを自分で構築・運用するのとは対照的です。

## 追加：外部ID（ゲスト招待）

Microsoft Entra External IDは、組織外のユーザー（取引先やパートナー）との連携のための仕組みです。B2Bコラボレーションでは、相手をゲストユーザーとして招待し、相手は自分の組織のアカウントやソーシャルIDでサインインしたまま、自社のアプリやリソースにアクセスできます。アカウントを自社で新規発行する必要がなく、条件付きアクセスや多要素認証（MFA）も適用できます。

顧客向けアプリのサインアップ・サインインを担う消費者向けのID管理もExternal IDの範囲です。「外部の人を招待して共同作業する」ならB2Bのゲスト招待、と覚えます。

## 追加：Microsoft Defender for Cloud

Microsoft Defender for Cloudは、Azureやマルチクラウド環境のセキュリティ態勢管理（CSPM）とワークロード保護（CWPP）を担うサービスです。設定の不備や脆弱性を評価してセキュアスコアと推奨事項を示し、VM・SQL・ストレージなどへの脅威を検出・保護します。規制コンプライアンスの状況確認もできます。

Microsoft Sentinelとの区別が問われます。Sentinelはログを集めて分析・対応するSIEM/SOARで、「態勢を評価して守る」のがDefender for Cloud、「ログから脅威を検出して対応する」のがSentinelです。

## 追加：多層防御（defense in depth）

多層防御は、物理セキュリティ、IDとアクセス、境界、ネットワーク、コンピューティング、アプリケーション、データという複数の層に、それぞれ対策を置く考え方です。1つの層が突破されても次の層が残るため、全体が一度に破られにくくなります。

最も外側のファイアウォールだけを強固にして内側を信頼する形や、すべてのリソースに同じパスワードを設定する形は、逆の考え方です。セキュリティ対策をプロバイダーに任せきりにすることもできず、データとアクセス管理は利用者責任のままです（共同責任モデル）。
