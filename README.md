# 学習まとめスペース

Rust・Azure (AZ-900)・C++ の学習トピックと選択問題クイズをまとめた、個人用のWebアプリです。
Museの学習まとめスペースの内容（Rust 17トピック、Azure 9トピック、Azureクイズ62問、Rustクイズ14問）を移行したもので、Dockerで自分のPCにデプロイして使えます。

## 技術スタック

- フロントエンド: Svelte 5 + TypeScript + Vite（SPA）
- バックエンド: Rust + Axum + Tokio
- DB: SQLite（sqlx）
- 実行: Docker単一コンテナ（AxumがAPIと静的フロントエンドの両方を配信。本番イメージにNode.jsは含まれません）

## Windowsでの起動（Docker Desktop）

前提: [Docker Desktop for Windows](https://www.docker.com/products/docker-desktop/) がインストールされ、起動していること。

1. このプロジェクトを任意のフォルダに展開します（例: `C:\Users\<ユーザー名>\learning-space`）。
2. PowerShellでそのフォルダへ移動して起動します。

```powershell
cd C:\Users\<ユーザー名>\learning-space
docker compose up -d --build
```

3. ブラウザで <http://localhost:8080> を開きます。

初回起動時に、トピック・問題のseedデータと、`data\progress-import.json` に入っている個人の進捗（理解度・履歴・正誤など）が自動で取り込まれます。

### 「Virtual Machine Platform is not enabled」と出る場合

Docker DesktopのWSL 2バックエンドには、Windows機能「仮想マシン プラットフォーム」が必要です。管理者として開いたPowerShellで次を実行し、Windowsを再起動してください（Docker Desktopだけの再起動では足りません）。

```powershell
Enable-WindowsOptionalFeature -Online -FeatureName VirtualMachinePlatform
```

### Dドライブで使う場合

- プロジェクト自体は `D:\learning-space` のようにDドライブへ展開して構いません。その場合、`data\app.db` もDドライブに保存されます。
- Dockerイメージやビルドキャッシュを置くディスクイメージもDドライブへ移せます。Docker Desktopが起動した状態で **Settings → Resources → Advanced → Disk image location** を `D:\Docker\data` などに変更し、**Apply & Restart** を押してください。
- Docker Desktop本体や設定の一部はCドライブに残ります。DドライブはNTFSの内蔵ドライブを推奨します（リムーバブル／ネットワークドライブは避けてください）。

### 停止・再起動・ログ

```powershell
docker compose down          # 停止（データは data\ に残ります）
docker compose up -d         # 再起動
docker compose logs -f app   # ログを見る
docker compose ps            # 状態確認
```

### 更新（コードやseedを変更したとき）

```powershell
docker compose up -d --build
```

seed（`seed\content.json`）の変更は起動時に冪等に反映されます。自分で追加したトピック・問題や、削除したseedトピックは上書きされません。

## データの置き場所とバックアップ

- 学習データ本体は `data\app.db`（SQLiteファイル1つ）です。
- **バックアップ**: アプリを停止してから `data` フォルダごとコピーしてください。

```powershell
docker compose down
Copy-Item -Recurse data data-backup-20270101
docker compose up -d
```

- **復元**: アプリを停止し、`data` フォルダをバックアップで置き換えてから起動します。
- `data\progress-import.json` は初回起動時に一度だけ取り込まれます。取り込み後は削除しても構いません（残しておいても、再取り込みはされません）。ただし `data\app.db` を削除して初期化した場合は、再度取り込まれます。

## パスワード認証（任意）

初期状態ではログインなしで、このPC（localhost）からだけアクセスできます。
LAN公開する場合など、パスワードを付けたいときは `.env` ファイルを作成します。

パスワードのSHA-256ハッシュをPowerShellで作る例:

```powershell
$pw = "ここにパスワード"
$bytes = [System.Text.Encoding]::UTF8.GetBytes($pw)
$hash = [System.Security.Cryptography.SHA256]::HashData($bytes)
[Convert]::ToHexString($hash).ToLower()
```

出力された文字列を `.env` に書きます（`.env.example` も参照）。

```text
APP_PASSWORD_HASH=（出力されたハッシュ）
```

その後 `docker compose up -d` で再起動すると、ログイン画面が表示されます。
平文パスワードを直接書く `APP_PASSWORD=` も使えますが、ハッシュの方が安全です。
パスワードはDBには保存されません。ログイン後はHttpOnly / SameSite=Lax のセッションCookieで保持されます（30日間）。

## LAN公開（任意・注意）

自宅Wi-Fi内のスマホなどから使いたい場合は、`docker-compose.yml` のポート設定を変更します。

```yaml
ports:
  - "${APP_PORT:-8080}:8080"   # 127.0.0.1: を外す
```

再起動後、`http://<PCのIPアドレス>:8080` でアクセスできます。PCのIPアドレスはPowerShellの `ipconfig` で確認できます。

注意:

- 同じWi-Fiにつながっている人は誰でもアクセスできるようになります。**パスワード認証の有効化を強くおすすめします。**
- Windowsファイアウォールで許可を求められたら、プライベートネットワークのみ許可してください。
- ルーターのポート開放はしないでください。外出先から使いたい場合は、TailscaleなどのVPN経由にするのが安全です。
- LAN内はHTTP（暗号化なし）です。パスワードも平文で流れます。信頼できる自宅ネットワーク内での利用を前提にしてください。

## 機能

- トピック一覧・詳細（カテゴリ／グループ表示、検索、理解度・グループでの絞り込み）
- 色付きコードブロック、図解、C++との比較表、間違えやすいポイント
- 理解度（未設定／理解した／復習したい）とメモの保存、新規トピック追加、編集、削除（確認付き）
- クイズ（カテゴリ選択、全範囲10問／復習マークのみ／分野指定／トピック指定／条件指定）
  - 条件指定は金・銀・銅・要復習・未回答を複数選択できます
  - 問題と選択肢はシャッフルされ、「選択 → 回答する」の2段階で回答します
  - 間違えた問題のトピックには自動で復習マークが付きます（正解しても自動では外れません）
  - 途中再開・破棄に対応しています（未確定の選択も保存されます）
  - 問題ID（AZ-001、RS-001など）を表示します。問題追加時はカテゴリ末尾のIDが自動採番され、削除済みIDは再利用されません
- 問題ごとの直近3回の正誤による印（金=3回正解、銀=2回、銅=1回、要復習=0回、未回答）
- クイズトップに印の分布グラフ、カテゴリ別達成率、今日解いた数、連続日数、正解率推移（直近14日）
- クイズ履歴

## データseedの仕組み

- `seed/content.json`: カテゴリ・グループ・トピック・問題のコンテンツ。Gitで管理でき、起動時に冪等にDBへ投入されます。問題を追加・修正したい場合はこのファイルを編集して再起動するか、アプリ画面から問題を追加してください（画面から追加した問題はDBに保存され、seedには書き戻されません）。
- `data/progress-import.json`: 個人の進捗（理解度・メモ・履歴・正誤・回答イベント）。`.gitignore` 対象で、GitHubには上がりません。初回起動時に一度だけ取り込まれます。
- トピックのブロック形式: `section`（見出し＋Markdown本文）、`points`（箇条書き）、`code`（言語・タイトル・コード・キャプション）、`diagram`（`kind` で図解の種類を指定＋キャプション）、`compare`（比較表）、`pitfalls`（間違えやすいポイント）。

## 開発手順

Dockerなしで開発する場合（RustとNode.jsが必要です）。

```powershell
# バックエンド（ターミナル1）
cargo run

# フロントエンド（ターミナル2）。/api は localhost:8080 へプロキシされます
cd frontend
npm install
npm run dev
```

ブラウザで <http://localhost:5173> を開きます。

検証コマンド:

```powershell
cargo test
cd frontend
npm run check   # 型チェック
npm run build   # 本番ビルド
```

主な環境変数:

| 変数 | 既定値 | 説明 |
| --- | --- | --- |
| `HOST` / `PORT` | `0.0.0.0` / `8080` | 待ち受けアドレス |
| `DATABASE_PATH` | `data/app.db` | SQLiteファイル |
| `CONTENT_SEED_PATH` | `seed/content.json` | コンテンツseed |
| `PROGRESS_IMPORT_PATH` | `data/progress-import.json` | 進捗インポート |
| `STATIC_DIR` | `frontend/dist` | 静的フロントエンド |
| `APP_PASSWORD_HASH` / `APP_PASSWORD` | （なし） | 設定するとパスワード認証が有効 |
| `SESSION_SECRET` | （自動生成） | セッション署名用秘密鍵 |

## ディレクトリ構成

```text
.
├── Cargo.toml / Cargo.lock
├── Dockerfile / docker-compose.yml
├── seed/
│   └── content.json        # トピック・問題のseed（Git管理）
├── data/
│   ├── app.db              # SQLite DB（実行時に作成、Git管理外）
│   └── progress-import.json # 個人進捗の初回取り込み用（Git管理外）
├── src/
│   ├── main.rs             # エントリポイント
│   ├── lib.rs              # 設定・ルーティング・起動処理
│   ├── routes.rs           # APIハンドラ
│   ├── db.rs               # スキーマ・seed/進捗インポート
│   ├── auth.rs             # パスワード認証・セッションCookie
│   └── models.rs           # seed/進捗のデータ型
├── tests/
│   └── api.rs              # API統合テスト
└── frontend/
    ├── package.json
    └── src/
        ├── App.svelte      # 画面全体
        └── lib/            # APIクライアント、型、Markdown/コード/図解コンポーネント
```
