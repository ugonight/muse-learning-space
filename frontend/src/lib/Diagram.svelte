<script lang="ts">
  let { kind = '', caption = '' }: { kind?: string; caption?: string } = $props();

  interface Node { label: string; sub?: string; tone?: 'ok' | 'ng' | 'accent' }
  interface Spec { nodes: Node[]; arrows?: string[] }

  const SPECS: Record<string, Spec> = {
    cycle: {
      nodes: [
        { label: '親', sub: 'Rc<子> で所有', tone: 'ok' },
        { label: '子', sub: 'Weak<親> は所有しない', tone: 'accent' },
        { label: '循環を断ち切る', sub: 'カウントが0になり解放', tone: 'ok' },
      ],
      arrows: ['所有する →', '← 弱い参照'],
    },
    guard: {
      nodes: [
        { label: 'borrow_mut()', sub: 'RefMutガード取得' },
        { label: 'ガード生存中', sub: '借用フラグ ON', tone: 'ng' },
        { label: 'drop(a) / スコープ終了', sub: '借用フラグ OFF', tone: 'ok' },
      ],
      arrows: ['→', '→'],
    },
    'partial-move': {
      nodes: [
        { label: 'u.name', sub: 'ムーブ済み・使えない', tone: 'ng' },
        { label: 'u.age', sub: 'Copyなので読める', tone: 'ok' },
        { label: 'u 全体', sub: 'ムーブ済みを含むため使えない', tone: 'ng' },
      ],
      arrows: ['／', '／'],
    },
    lifetime: {
      nodes: [
        { label: 'x の生存期間', sub: '長い' },
        { label: '重なり（短い方）', sub: "戻り値 'a はここまで", tone: 'accent' },
        { label: 'y の生存期間', sub: '短い' },
      ],
      arrows: ['∩', '∩'],
    },
    nll: {
      nodes: [
        { label: 'クロージャの借用', sub: '最後の呼び出しで終了', tone: 'ok' },
        { label: 'RefMutガード', sub: 'Dropがあるのでスコープ終了まで', tone: 'ng' },
      ],
      arrows: ['≠'],
    },
    'send-sync': {
      nodes: [
        { label: 'Send', sub: '別スレッドへ渡せる' },
        { label: 'Sync', sub: '複数スレッドで共有できる' },
        { label: 'Cell / RefCell', sub: 'SendだがSyncでない', tone: 'accent' },
        { label: 'Mutex / Arc', sub: 'SendかつSync', tone: 'ok' },
      ],
      arrows: ['／', '→', '／'],
    },
    mutex: {
      nodes: [
        { label: 'lock() 取得', sub: 'ガード保持中' },
        { label: '再び lock()', sub: '自分の解放を待つ', tone: 'ng' },
        { label: 'デッドロック', sub: '誰も進めない', tone: 'ng' },
      ],
      arrows: ['→', '→'],
    },
    question: {
      nodes: [
        { label: 'Result', sub: '? 演算子' },
        { label: 'Ok(v)', sub: '値を取り出して継続', tone: 'ok' },
        { label: 'Err(e)', sub: 'From変換して早期リターン', tone: 'accent' },
      ],
      arrows: ['→', '／'],
    },
    shadowing: {
      nodes: [
        { label: 'let x = 1', sub: '最初の x' },
        { label: 'let x = x + 1', sub: '同名の新しい変数', tone: 'accent' },
        { label: 'mut の再代入', sub: '同じ変数への代入とは別物' },
      ],
      arrows: ['→', '≠'],
    },
    utf8: {
      nodes: [
        { label: 'あ', sub: '3バイト (0–3)' },
        { label: 'い', sub: '3バイト (3–6)' },
        { label: 'う', sub: '3バイト (6–9)' },
        { label: '境界は 0,3,6,9', sub: '途中では切れない', tone: 'accent' },
      ],
      arrows: ['+', '+', '='],
    },
    'option-entry': {
      nodes: [
        { label: 'get(&key)', sub: 'Some / None を返す' },
        { label: 'entry(key)', sub: '有無によらず &mut を返す', tone: 'accent' },
        { label: 'or_insert', sub: 'なければ入れて参照を返す', tone: 'ok' },
      ],
      arrows: ['／', '→'],
    },
    match: {
      nodes: [
        { label: '全バリアント列挙', sub: '網羅性チェックOK', tone: 'ok' },
        { label: '_ ワイルドカード', sub: '残りをまとめる', tone: 'accent' },
        { label: 'どちらもない', sub: 'コンパイルエラー', tone: 'ng' },
      ],
      arrows: ['または', '／'],
    },
    iterator: {
      nodes: [
        { label: 'iter().map(...)', sub: 'まだ何も実行されない' },
        { label: 'collect()', sub: '要素を引っ張る', tone: 'accent' },
        { label: 'クロージャ実行', sub: '1要素ごとに1回', tone: 'ok' },
      ],
      arrows: ['→', '→'],
    },
    derive: {
      nodes: [
        { label: '#[derive(Debug)]', sub: 'フィールド構成から' },
        { label: '定型 impl を生成', sub: '手書きと等価', tone: 'ok' },
      ],
      arrows: ['→'],
    },
    serde: {
      nodes: [
        { label: '構造体', sub: 'Serialize' },
        { label: 'serde_json', sub: '形式の担当', tone: 'accent' },
        { label: 'JSON文字列', sub: 'Deserialize で戻す' },
      ],
      arrows: ['→', '⇄'],
    },
    future: {
      nodes: [
        { label: 'async fn 呼び出し', sub: 'Futureを作るだけ' },
        { label: 'ランタイムが poll', sub: '実行を進める', tone: 'accent' },
        { label: '.await', sub: '結果を受け取る', tone: 'ok' },
      ],
      arrows: ['→', '→'],
    },
    'error-crates': {
      nodes: [
        { label: 'anyhow', sub: '表示して終わるアプリ向け', tone: 'accent' },
        { label: 'thiserror', sub: '利用者に分岐させるライブラリ向け', tone: 'ok' },
      ],
      arrows: ['／'],
    },
  };

  const spec = $derived(SPECS[kind]);
</script>

<figure class="diagram">
  {#if spec}
    <div class="diagram-flow">
      {#each spec.nodes as node, i}
        {#if i > 0}<span class="diagram-arrow">{spec.arrows?.[i - 1] ?? '→'}</span>{/if}
        <div class="diagram-node {node.tone ?? ''}">
          <div class="diagram-label">{node.label}</div>
          {#if node.sub}<div class="diagram-sub">{node.sub}</div>{/if}
        </div>
      {/each}
    </div>
  {/if}
  {#if caption}<figcaption class="diagram-caption">{caption}</figcaption>{/if}
</figure>
