<script lang="ts">
  import type { Category, Group, Mark, NewQuestionDraft, Question, QuizMode, QuizSession, Topic } from '../types';
  import { MARK_LABELS } from '../types';
  import { achievement, distributionOf, MARKS, quizStats, trendPointsOf } from '../quiz-utils';
  import type { AnswerEvent } from '../types';
  import AddQuestionForm from './AddQuestionForm.svelte';
  import DistributionBar from './DistributionBar.svelte';

  let {
    categoryName,
    categories,
    groups,
    topics,
    questions,
    allQuestions,
    answerEvents,
    savedSession,
    historyCount,
    busy,
    onStart,
    onResume,
    onDiscard,
    onAddQuestion,
  }: {
    categoryName: string;
    categories: Category[];
    groups: Group[];
    topics: Topic[];
    questions: Question[];
    allQuestions: Question[];
    answerEvents: AnswerEvent[];
    savedSession: QuizSession | null;
    historyCount: number;
    busy: boolean;
    onStart: (
      mode: QuizMode,
      selection: { groupId: string; topicId: string; conditionMarks: Mark[] },
    ) => void;
    onResume: () => void;
    onDiscard: () => void;
    onAddQuestion: (draft: NewQuestionDraft, done: () => void) => void;
  } = $props();

  let quizMode = $state<QuizMode>('group');
  let quizGroupId = $state('');
  let quizTopicId = $state('');
  let conditionMarks = $state<Mark[]>(['unanswered']);
  let showAddQuestion = $state(false);

  // カテゴリ切替時に分野・トピックの初期選択を合わせる（従来のApp側effect相当）
  $effect(() => {
    if (!groups.some((g) => g.id === quizGroupId)) quizGroupId = groups[0]?.id ?? '';
    if (!topics.some((t) => t.id === quizTopicId)) quizTopicId = topics[0]?.id ?? '';
  });

  const distribution = $derived(distributionOf(questions));
  const stats = $derived(quizStats(answerEvents));
  const trendPoints = $derived(trendPointsOf(stats));
  const reviewCount = $derived(questions.filter((q) => q.topicStatus === 'review').length);

  function start(mode: QuizMode) {
    onStart(mode, { groupId: quizGroupId, topicId: quizTopicId, conditionMarks });
  }
</script>

<div class="page-head">
  <p class="eyebrow">クイズ</p>
  <h1>{categoryName}</h1>
</div>
{#if questions.length === 0}
  <section class="card">
    <p class="muted">このカテゴリにはまだ問題がありません。トピックを追加してから、問題を追加してください。</p>
  </section>
{:else}
  <div class="stats-grid">
    <div class="stat">
      <span class="stat-value">{stats.todayCount}</span>
      <span class="stat-label">今日解いた数</span>
    </div>
    <div class="stat">
      <span class="stat-value">{stats.streak}日</span>
      <span class="stat-label">連続日数</span>
    </div>
    <div class="stat">
      <span class="stat-value">{achievement(questions)}%</span>
      <span class="stat-label">達成率</span>
    </div>
  </div>

  <section class="card">
    <h2>印の分布</h2>
    <DistributionBar {distribution} total={questions.length} />
  </section>

  <section class="card">
    <h2>カテゴリ別達成率</h2>
    <ul class="achievement-list">
      {#each categories as cat}
        <li>
          <span>{cat.name}</span>
          <span class="achievement-bar">
            <span style="width: {achievement(allQuestions.filter((q) => q.categoryId === cat.id))}%"></span>
          </span>
          <span>
            {allQuestions.filter((q) => q.categoryId === cat.id).length === 0
              ? '—'
              : `${achievement(allQuestions.filter((q) => q.categoryId === cat.id))}%`}
          </span>
        </li>
      {/each}
    </ul>

    <h2>正解率推移（直近14日）</h2>
    {#if trendPoints.length === 0}
      <p class="muted">まだ回答データがありません。</p>
    {:else}
      <svg class="trend" viewBox="0 0 300 110" role="img" aria-label="正解率推移グラフ">
        <line x1="10" y1="90" x2="290" y2="90" class="axis" />
        <line x1="10" y1="10" x2="10" y2="90" class="axis" />
        {#if trendPoints.length > 1}
          <polyline
            points={trendPoints.map((p) => `${p.x},${p.y}`).join(' ')}
            class="trend-line"
          />
        {/if}
        {#each trendPoints as p}
          <circle cx={p.x} cy={p.y} r="3" class="trend-dot">
            <title>{p.label}: {p.rate}%（{p.total}問）</title>
          </circle>
        {/each}
        <text x="10" y="105" class="axis-label">{stats.trend[0].label}</text>
        <text x="262" y="105" class="axis-label">{stats.trend[13].label}</text>
      </svg>
    {/if}
  </section>

  {#if savedSession}
    <div class="resume-banner">
      <p>
        進行中のクイズがあります（{savedSession.targetLabel}、
        {savedSession.index + 1} / {savedSession.questions.length} 問目）。
      </p>
      <div class="actions">
        <button class="primary" onclick={onResume}>途中から再開</button>
        <button onclick={onDiscard}>破棄する</button>
      </div>
    </div>
  {/if}

  <div class="start-cards">
    <button class="start-card primary-card" onclick={() => start('all')}>
      <span class="start-title">全範囲10問</span>
      <span class="start-meta">{categoryName}からランダムに10問</span>
    </button>
    <button
      class="start-card"
      disabled={reviewCount === 0}
      onclick={() => start('review')}
    >
      <span class="start-title">復習マークのみ</span>
      <span class="start-meta">
        復習したいトピックの問題 {reviewCount}問
      </span>
    </button>
  </div>

  <section class="card">
    <h2>分野・トピック・条件を指定</h2>
    <div class="mode-list">
      <label><input type="radio" bind:group={quizMode} value="group" /> 分野指定</label>
      {#if quizMode === 'group'}
        <select bind:value={quizGroupId}>
          {#each groups as g}
            <option value={g.id}>
              {g.name}（{questions.filter((q) => q.groupId === g.id).length}問）
            </option>
          {/each}
        </select>
      {/if}
      <label><input type="radio" bind:group={quizMode} value="topic" /> トピック指定</label>
      {#if quizMode === 'topic'}
        <select bind:value={quizTopicId}>
          {#each topics as t}
            <option value={t.id}>
              {t.title}（{questions.filter((q) => q.topicId === t.id).length}問）
            </option>
          {/each}
        </select>
      {/if}
      <label><input type="radio" bind:group={quizMode} value="condition" /> 条件指定（複数選択可）</label>
      {#if quizMode === 'condition'}
        <div class="condition-list">
          {#each MARKS as mark}
            <label>
              <input
                type="checkbox"
                checked={conditionMarks.includes(mark)}
                onchange={(e) => {
                  const checked = (e.currentTarget as HTMLInputElement).checked;
                  conditionMarks = checked
                    ? [...conditionMarks, mark]
                    : conditionMarks.filter((m) => m !== mark);
                }}
              />
              <span class="mark mark-{mark}">{MARK_LABELS[mark]}</span>
              {distribution[mark]}問
            </label>
          {/each}
        </div>
      {/if}
    </div>
    <div class="actions">
      <button class="primary" onclick={() => start(quizMode)}>クイズ開始</button>
      <button onclick={() => (showAddQuestion = !showAddQuestion)}>問題を追加</button>
    </div>

    {#if showAddQuestion}
      <AddQuestionForm
        {categoryName}
        {topics}
        {busy}
        onSubmit={(draft) => onAddQuestion(draft, () => (showAddQuestion = false))}
      />
    {/if}
  </section>

  <a class="row-card" href="#/history">
    <span>クイズ履歴</span>
    <span class="row-card-meta">{historyCount}件 ›</span>
  </a>
{/if}
