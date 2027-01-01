<script lang="ts">
  import type { Category } from '../types';

  let {
    categories,
    categoryId,
    topicCount,
    questionCount,
    metaOrder,
    onSelect,
  }: {
    categories: Category[];
    categoryId: string;
    topicCount: (id: string) => number;
    questionCount: (id: string) => number;
    metaOrder: 'question-first' | 'topic-first';
    onSelect: (id: string) => void;
  } = $props();
</script>

<div class="category-cards" role="tablist" aria-label="カテゴリ">
  {#each categories as cat}
    <button
      class="category-card cat-{cat.id}{categoryId === cat.id ? ' active' : ''}"
      onclick={() => onSelect(cat.id)}
    >
      <span class="category-name">{cat.name}</span>
      <span class="category-meta">
        {#if metaOrder === 'question-first'}
          {questionCount(cat.id)}問 ・ {topicCount(cat.id)}トピック
        {:else}
          {topicCount(cat.id)}トピック ・ {questionCount(cat.id)}問
        {/if}
      </span>
    </button>
  {/each}
</div>
