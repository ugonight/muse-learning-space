<script lang="ts">
  import type { Category, Group, NewTopicDraft, Topic } from '../types';
  import { statusLabel } from '../quiz-utils';
  import AddTopicForm from './AddTopicForm.svelte';
  import CategoryCards from './CategoryCards.svelte';

  let {
    categories,
    categoryId,
    categoryName,
    categoryNote,
    groups,
    topics,
    topicCount,
    questionCount,
    busy,
    onSelectCategory,
    onAddTopic,
  }: {
    categories: Category[];
    categoryId: string;
    categoryName: string;
    categoryNote: string | undefined;
    groups: Group[];
    topics: Topic[];
    topicCount: (id: string) => number;
    questionCount: (id: string) => number;
    busy: boolean;
    onSelectCategory: (id: string) => void;
    onAddTopic: (draft: NewTopicDraft, done: () => void) => void;
  } = $props();

  let search = $state('');
  let statusFilter = $state('all');
  let groupFilter = $state('all');
  let showAddTopic = $state(false);

  // カテゴリが変わったらグループ絞り込みをリセットする（従来のApp側effect相当）
  let lastCategoryId: string | null = null;
  $effect(() => {
    if (lastCategoryId !== null && categoryId !== lastCategoryId) {
      groupFilter = 'all';
    }
    lastCategoryId = categoryId;
  });

  const understoodCount = $derived(topics.filter((t) => t.status === 'understood').length);

  const filteredTopics = $derived(
    topics.filter((t) => {
      if (statusFilter !== 'all' && t.status !== statusFilter) return false;
      if (groupFilter !== 'all' && t.groupId !== groupFilter) return false;
      if (search.trim()) {
        const s = search.trim().toLowerCase();
        const hay = `${t.title} ${t.summary} ${t.tags.join(' ')}`.toLowerCase();
        if (!hay.includes(s)) return false;
      }
      return true;
    }),
  );

  const topicsByGroup = $derived.by(() => {
    const result: { groupId: string | null; name: string; topics: Topic[] }[] = [];
    for (const g of groups) {
      const list = filteredTopics.filter((t) => t.groupId === g.id);
      if (list.length > 0) result.push({ groupId: g.id, name: g.name, topics: list });
    }
    const ungrouped = filteredTopics.filter((t) => !t.groupId || !groups.some((g) => g.id === t.groupId));
    if (ungrouped.length > 0) result.push({ groupId: null, name: 'その他', topics: ungrouped });
    return result;
  });
</script>

<CategoryCards
  {categories}
  {categoryId}
  {topicCount}
  {questionCount}
  metaOrder="topic-first"
  onSelect={onSelectCategory}
/>

<div class="page-head">
  <p class="eyebrow">{categoryName}</p>
  <h1>理解した {understoodCount} / {topics.length} トピック</h1>
  <div class="progress-bar" aria-label="理解したトピックの割合">
    <div style="width: {topics.length === 0 ? 0 : (understoodCount / topics.length) * 100}%"></div>
  </div>
  {#if categoryNote}
    <p class="muted">{categoryNote}</p>
  {/if}
</div>

<a class="row-card quiz-link-card" href="#/quiz">
  <span>クイズで確認する</span>
  <span class="row-card-meta">{questionCount(categoryId)}問 ›</span>
</a>

<section class="card list-card">
  <div class="list-header">
    <h2>トピック一覧</h2>
    <button class="primary" onclick={() => (showAddTopic = !showAddTopic)}>トピックを追加</button>
  </div>

  {#if showAddTopic}
    <AddTopicForm {groups} {busy} onSubmit={(draft) => onAddTopic(draft, () => (showAddTopic = false))} />
  {/if}

  <div class="filters">
    <input type="search" class="search-input" placeholder="検索（タイトル・要約・タグ）" bind:value={search} />
    <select bind:value={groupFilter} aria-label="グループで絞り込み">
      <option value="all">すべてのグループ</option>
      {#each groups as g}<option value={g.id}>{g.name}</option>{/each}
    </select>
  </div>
  <div class="chip-row" role="group" aria-label="理解度で絞り込み">
    {#each [['all', 'すべて'], ['unmarked', '未設定'], ['understood', '理解した'], ['review', '復習したい']] as [value, label]}
      <button
        class="chip{statusFilter === value ? ' active' : ''}"
        onclick={() => (statusFilter = value)}
      >
        {label}
      </button>
    {/each}
  </div>

  {#if topics.length === 0}
    <p class="muted">このカテゴリにはまだトピックがありません。「トピックを追加」から作成できます。</p>
  {:else if filteredTopics.length === 0}
    <p class="muted">条件に合うトピックがありません。</p>
  {:else}
    {#each topicsByGroup as section}
      <h2 class="group-heading">{section.name}</h2>
      <ul class="topic-list">
        {#each section.topics as topic}
          <li class="topic-card">
            <div class="topic-card-head">
              <a class="topic-title" href="#/topic/{encodeURIComponent(topic.id)}">{topic.title}</a>
              <span class="status status-{topic.status}">{statusLabel(topic.status)}</span>
            </div>
            <p class="topic-summary">{topic.summary}</p>
            <p class="tags">
              {#each topic.tags as tag}<span class="tag">{tag}</span>{/each}
            </p>
          </li>
        {/each}
      </ul>
    {/each}
  {/if}
</section>
