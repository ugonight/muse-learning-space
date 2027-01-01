<script lang="ts">
  let {
    route,
    totalQuestionCount,
    showLogout,
    onLogout,
  }: {
    route: string;
    totalQuestionCount: number;
    showLogout: boolean;
    onLogout: () => void;
  } = $props();
</script>

<header class="app-header">
  <nav class="segmented" aria-label="メインナビゲーション">
    <a href="#/topics" class={route.startsWith('#/topic') ? 'active' : undefined}>学習ノート</a>
    <a href="#/quiz" class={route === '#/quiz' ? 'active' : undefined}>
      クイズ{#if totalQuestionCount > 0}<span class="segmented-count">{totalQuestionCount}問</span>{/if}
    </a>
  </nav>
  <div class="top-actions">
    <a href="#/history" class={route === '#/history' ? 'active' : undefined}>履歴</a>
    {#if showLogout}
      <button class="link-button" onclick={onLogout}>ログアウト</button>
    {/if}
  </div>
</header>
