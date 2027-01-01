<script lang="ts">
  import type { EditTopicDraft, Group, Question, Topic } from '../types';
  import BlockView from '../BlockView.svelte';
  import MarkBadge from './MarkBadge.svelte';


  let {
    topic,
    categoryName,
    groupName,
    groups,
    relatedQuestions,
    onSetStatus,
    onSaveMemo,
    onSaveEdit,
    onDelete,
    onStartQuiz,
  }: {
    topic: Topic;
    categoryName: string;
    groupName: string;
    groups: Group[];
    relatedQuestions: Question[];
    onSetStatus: (topic: Topic, status: string) => void;
    onSaveMemo: (topic: Topic, memo: string) => void;
    onSaveEdit: (topic: Topic, draft: EditTopicDraft, done: () => void) => void;
    onDelete: (topic: Topic) => void;
    onStartQuiz: (topic: Topic, questions: Question[]) => void;
  } = $props();

  let memoDraft = $state('');
  let editingTopic = $state(false);
  let editDraft = $state<EditTopicDraft>({ title: '', summary: '', tags: '', groupId: '' });

  $effect(() => {
    memoDraft = topic.memo;
  });

  function startEdit() {
    editDraft = {
      title: topic.title,
      summary: topic.summary,
      tags: topic.tags.join(', '),
      groupId: topic.groupId ?? '',
    };
    editingTopic = true;
  }
</script>

<p class="back-link"><a href="#/topics">← 一覧に戻る</a></p>
<section class="card">
  <p class="eyebrow">
    {categoryName}
    {#if topic.groupId} / {groupName}{/if}
    {#if typeof topic.extra.subcategory === 'string' && topic.extra.subcategory}
      / {topic.extra.subcategory}
    {/if}
  </p>
  <h1>{topic.title}</h1>
  <p class="summary">{topic.summary}</p>
  <p class="tags">
    {#each topic.tags as tag}<span class="tag">{tag}</span>{/each}
  </p>

  <div class="topic-controls">
    <label>
      理解度
      <select
        value={topic.status}
        onchange={(e) => onSetStatus(topic, (e.currentTarget as HTMLSelectElement).value)}
      >
        <option value="unmarked">未設定</option>
        <option value="understood">理解した</option>
        <option value="review">復習したい</option>
      </select>
    </label>
    <button onclick={startEdit}>編集</button>
    <button class="danger" onclick={() => onDelete(topic)}>削除</button>
  </div>

  {#if editingTopic}
    <form
      class="form"
      onsubmit={(e) => {
        e.preventDefault();
        onSaveEdit(topic, editDraft, () => (editingTopic = false));
      }}
    >
      <label>タイトル<input bind:value={editDraft.title} required /></label>
      <label>要約<textarea bind:value={editDraft.summary} rows="2"></textarea></label>
      <label>タグ（カンマ区切り）<input bind:value={editDraft.tags} /></label>
      <label>
        グループ
        <select bind:value={editDraft.groupId}>
          <option value="">（なし）</option>
          {#each groups as g}
            <option value={g.id}>{g.name}</option>
          {/each}
        </select>
      </label>
      <div class="actions">
        <button class="primary">保存</button>
        <button type="button" onclick={() => (editingTopic = false)}>キャンセル</button>
      </div>
    </form>
  {/if}

  {#each topic.blocks as block}
    <BlockView {block} />
  {/each}

  <h2>自分のメモ</h2>
  <textarea class="memo" bind:value={memoDraft} rows="5" placeholder="メモを書く"></textarea>
  <div class="actions">
    <button class="primary" onclick={() => onSaveMemo(topic, memoDraft)}>メモを保存</button>
  </div>

  {#if relatedQuestions.length > 0}
    <h2>関連問題（{relatedQuestions.length}問）</h2>
    <ul class="result-list">
      {#each relatedQuestions as q}
        <li>
          <span class="question-id">{q.id}</span>
          <MarkBadge question={q} />
          <span class="muted">{q.answerCount}回回答</span>
        </li>
      {/each}
    </ul>
    <div class="actions">
      <button class="primary" onclick={() => onStartQuiz(topic, relatedQuestions)}>
        このトピックでクイズ
      </button>
    </div>
  {/if}
</section>
