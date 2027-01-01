<script lang="ts">
  import type { NewQuestionDraft, Topic } from '../types';


  let {
    categoryName,
    topics,
    busy,
    onSubmit,
  }: {
    categoryName: string;
    topics: Topic[];
    busy: boolean;
    onSubmit: (draft: NewQuestionDraft) => void;
  } = $props();

  let draft = $state<NewQuestionDraft>({
    topicId: '',
    prompt: '',
    code: '',
    choices: ['', '', '', ''],
    correctIndex: 0,
    explanation: '',
  });

  function submit(event: Event) {
    event.preventDefault();
    onSubmit(draft);
  }
</script>

<form class="form" onsubmit={submit}>
  <h3>問題を追加（{categoryName}）</h3>
  <label>
    トピック
    <select bind:value={draft.topicId} required>
      <option value="">選択してください</option>
      {#each topics as t}<option value={t.id}>{t.title}</option>{/each}
    </select>
  </label>
  <label>問題文（Markdown可）<textarea bind:value={draft.prompt} rows="3" required></textarea></label>
  <label>コード（任意）<textarea bind:value={draft.code} rows="5" class="mono"></textarea></label>
  {#each draft.choices as _, i}
    <label>
      選択肢{'ABCD'[i]}
      <span class="choice-input">
        <input type="radio" bind:group={draft.correctIndex} value={i} /> 正解
        <input bind:value={draft.choices[i]} required />
      </span>
    </label>
  {/each}
  <label>解説（Markdown可）<textarea bind:value={draft.explanation} rows="4"></textarea></label>
  <button class="primary" disabled={busy}>追加する</button>
</form>
