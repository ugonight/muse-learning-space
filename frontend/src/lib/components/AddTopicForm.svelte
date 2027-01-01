<script lang="ts">
  import type { Group, NewTopicDraft } from '../types';


  let {
    groups,
    busy,
    onSubmit,
  }: {
    groups: Group[];
    busy: boolean;
    onSubmit: (draft: NewTopicDraft) => void;
  } = $props();

  let draft = $state<NewTopicDraft>({ title: '', summary: '', tags: '', groupId: '', groupName: '', body: '' });

  function submit(event: Event) {
    event.preventDefault();
    onSubmit(draft);
  }
</script>

<form class="form" onsubmit={submit}>
  <label>タイトル<input bind:value={draft.title} required /></label>
  <label>要約<textarea bind:value={draft.summary} rows="2"></textarea></label>
  <label>タグ（カンマ区切り）<input bind:value={draft.tags} /></label>
  <label>
    グループ
    <select bind:value={draft.groupId}>
      <option value="">（新規グループ名を使う／なし）</option>
      {#each groups as g}<option value={g.id}>{g.name}</option>{/each}
    </select>
  </label>
  <label>新規グループ名（任意）<input bind:value={draft.groupName} /></label>
  <label>解説（Markdown可）<textarea bind:value={draft.body} rows="8"></textarea></label>
  <button class="primary" disabled={busy}>追加する</button>
</form>
