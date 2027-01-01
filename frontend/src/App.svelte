<script lang="ts">
  import { onMount } from 'svelte';
  import { api } from './lib/api';
  import type {
    ContentData, QuizData, Question, QuizSession, Topic, Mark,
  } from './lib/types';
  import { markOf, MARK_LABELS } from './lib/types';
  import BlockView from './lib/BlockView.svelte';
  import Markdown from './lib/Markdown.svelte';
  import CodeBlock from './lib/CodeBlock.svelte';

  let loading = $state(true);
  let error = $state('');
  let authEnabled = $state(false);
  let authenticated = $state(true);
  let password = $state('');
  let content = $state<ContentData | null>(null);
  let quiz = $state<QuizData | null>(null);
  let route = $state(location.hash || '#/topics');
  let categoryId = $state(localStorage.getItem('categoryId') ?? 'rust');

  // topic list filters
  let search = $state('');
  let statusFilter = $state('all');
  let groupFilter = $state('all');
  let showAddTopic = $state(false);
  let memoDraft = $state('');
  let editingTopic = $state(false);

  // quiz setup
  let quizMode = $state<'all' | 'review' | 'group' | 'topic' | 'condition'>('group');
  let quizGroupId = $state('');
  let quizTopicId = $state('');
  let conditionMarks = $state<Mark[]>(['unanswered']);
  let session = $state<QuizSession | null>(null);
  let result = $state<{ session: QuizSession; correct: number } | null>(null);
  let showAddQuestion = $state(false);
  let busy = $state(false);

  const categories = $derived(content?.categories ?? []);
  const groups = $derived((content?.groups ?? []).filter((g) => g.categoryId === categoryId));
  const topics = $derived((content?.topics ?? []).filter((t) => t.categoryId === categoryId));
  const questions = $derived((quiz?.questions ?? []).filter((q) => q.categoryId === categoryId));
  const questionById = $derived(new Map((quiz?.questions ?? []).map((q) => [q.id, q])));
  const categoryName = (id: string) => categories.find((c) => c.id === id)?.name ?? id;
  const categoryTopicCount = (id: string) =>
    (content?.topics ?? []).filter((t) => t.categoryId === id).length;
  const categoryQuestionCount = (id: string) =>
    (quiz?.questions ?? []).filter((q) => q.categoryId === id).length;
  const totalQuestionCount = $derived((quiz?.questions ?? []).length);
  const understoodCount = $derived(topics.filter((t) => t.status === 'understood').length);
  const groupName = (id: string | null) =>
    (content?.groups ?? []).find((g) => g.id === id)?.name ?? '';

  const routeTopicId = $derived(
    route.startsWith('#/topic/') ? decodeURIComponent(route.slice('#/topic/'.length)) : null,
  );
  const currentTopic = $derived(
    routeTopicId ? (content?.topics ?? []).find((t) => t.id === routeTopicId) ?? null : null,
  );

  const relatedQuestions = $derived(
    currentTopic ? (quiz?.questions ?? []).filter((q) => q.topicId === currentTopic.id) : [],
  );

  $effect(() => {
    localStorage.setItem('categoryId', categoryId);
    groupFilter = 'all';
    quizGroupId = groups[0]?.id ?? '';
    quizTopicId = topics[0]?.id ?? '';
  });

  $effect(() => {
    if (currentTopic) memoDraft = currentTopic.memo;
  });

  function onHashChange() {
    route = location.hash || '#/topics';
    window.scrollTo(0, 0);
  }

  async function loadAll() {
    error = '';
    try {
      const status = await api.authStatus();
      authEnabled = status.authEnabled;
      authenticated = status.authenticated;
      if (!authenticated) return;
      [content, quiz] = await Promise.all([api.content(), api.quizData()]);
      if (!categories.some((c) => c.id === categoryId) && content.categories.length > 0) {
        categoryId = content.categories[0].id;
      }
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      loading = false;
    }
  }

  onMount(() => {
    window.addEventListener('hashchange', onHashChange);
    loadAll();
    return () => window.removeEventListener('hashchange', onHashChange);
  });

  async function login(event: Event) {
    event.preventDefault();
    busy = true;
    try {
      await api.login(password);
      password = '';
      loading = true;
      await loadAll();
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      busy = false;
    }
  }

  async function logout() {
    await api.logout();
    content = null;
    quiz = null;
    session = null;
    await loadAll();
  }

  // ---------- topics ----------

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

  const statusLabel = (s: string) =>
    s === 'understood' ? '理解した' : s === 'review' ? '復習したい' : '未設定';

  let newTopic = $state({ title: '', summary: '', tags: '', groupId: '', groupName: '', body: '' });

  async function addTopic(event: Event) {
    event.preventDefault();
    busy = true;
    try {
      const created = await api.createTopic({
        categoryId,
        groupId: newTopic.groupId || null,
        groupName: newTopic.groupName || null,
        title: newTopic.title,
        summary: newTopic.summary,
        tags: newTopic.tags.split(',').map((s) => s.trim()).filter(Boolean),
        body: newTopic.body,
      });
      showAddTopic = false;
      newTopic = { title: '', summary: '', tags: '', groupId: '', groupName: '', body: '' };
      await loadAll();
      location.hash = `#/topic/${encodeURIComponent(created.id)}`;
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      busy = false;
    }
  }

  async function setTopicStatus(topic: Topic, status: string) {
    await api.updateTopicProgress(topic.id, { status });
    topic.status = status as Topic['status'];
    if (quiz) {
      for (const q of quiz.questions) if (q.topicId === topic.id) q.topicStatus = topic.status;
    }
  }

  async function saveMemo(topic: Topic) {
    await api.updateTopicProgress(topic.id, { memo: memoDraft });
    topic.memo = memoDraft;
  }

  let editDraft = $state({ title: '', summary: '', tags: '', groupId: '' });
  function startEdit(topic: Topic) {
    editDraft = {
      title: topic.title,
      summary: topic.summary,
      tags: topic.tags.join(', '),
      groupId: topic.groupId ?? '',
    };
    editingTopic = true;
  }
  async function saveEdit(topic: Topic) {
    await api.updateTopic(topic.id, {
      title: editDraft.title,
      summary: editDraft.summary,
      tags: editDraft.tags.split(',').map((s) => s.trim()).filter(Boolean),
      groupId: editDraft.groupId || null,
    });
    editingTopic = false;
    await loadAll();
  }

  async function deleteTopic(topic: Topic) {
    if (!confirm(`トピック「${topic.title}」を削除しますか？\n紐づくクイズ問題も削除されます。`)) return;
    await api.deleteTopic(topic.id);
    await loadAll();
    location.hash = '#/topics';
  }

  // ---------- quiz stats ----------

  const distribution = $derived.by(() => {
    const counts: Record<Mark, number> = { gold: 0, silver: 0, bronze: 0, review: 0, unanswered: 0 };
    for (const q of questions) counts[markOf(q)] += 1;
    return counts;
  });

  function achievement(qs: Question[]): number {
    if (qs.length === 0) return 0;
    const score = qs.reduce((sum, q) => {
      const m = markOf(q);
      return sum + (m === 'gold' ? 3 : m === 'silver' ? 2 : m === 'bronze' ? 1 : 0);
    }, 0);
    return Math.round((score / (qs.length * 3)) * 100);
  }

  const dayKey = (d: Date) =>
    `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;

  const stats = $derived.by(() => {
    const events = (quiz?.answerEvents ?? []).filter((e) => e.categoryId === categoryId);
    const today = dayKey(new Date());
    const todayCount = events.filter((e) => dayKey(new Date(e.createdAt)) === today).length;
    const days = new Set(events.map((e) => dayKey(new Date(e.createdAt))));
    let streak = 0;
    const cursor = new Date();
    if (!days.has(dayKey(cursor))) cursor.setDate(cursor.getDate() - 1);
    while (days.has(dayKey(cursor))) {
      streak += 1;
      cursor.setDate(cursor.getDate() - 1);
    }
    const trend: { date: string; label: string; total: number; rate: number }[] = [];
    for (let i = 13; i >= 0; i--) {
      const d = new Date();
      d.setDate(d.getDate() - i);
      const key = dayKey(d);
      const dayEvents = events.filter((e) => dayKey(new Date(e.createdAt)) === key);
      trend.push({
        date: key,
        label: `${d.getMonth() + 1}/${d.getDate()}`,
        total: dayEvents.length,
        rate: dayEvents.length
          ? Math.round((dayEvents.filter((e) => e.isCorrect).length / dayEvents.length) * 100)
          : 0,
      });
    }
    return { todayCount, streak, trend };
  });

  const trendPoints = $derived.by(() => {
    const pts = stats.trend
      .map((d, i) => ({ x: 10 + i * (280 / 13), y: 90 - d.rate * 0.8, ...d }))
      .filter((d) => d.total > 0);
    return pts;
  });

  // ---------- quiz play ----------

  function shuffle<T>(arr: T[]): T[] {
    const a = [...arr];
    for (let i = a.length - 1; i > 0; i--) {
      const j = Math.floor(Math.random() * (i + 1));
      [a[i], a[j]] = [a[j], a[i]];
    }
    return a;
  }

  const savedSession = $derived(
    (quiz?.sessions ?? []).find((s) => s.categoryId === categoryId)?.payload ?? null,
  );

  async function persistSession() {
    if (!session) return;
    try {
      await api.saveSession(session.categoryId, session);
    } catch {
      // 次の操作時に再保存されるため、ここでは握りつぶす
    }
  }

  function startQuiz(pool: Question[], mode: string, label: string, topicId: string | null = null) {
    if (pool.length === 0) {
      error = '対象の問題がありません。';
      return;
    }
    error = '';
    result = null;
    session = {
      categoryId,
      mode,
      targetLabel: label,
      topicId,
      questions: shuffle(pool).map((q) => ({
        questionId: q.id,
        choiceOrder: shuffle(q.choices.map((_, i) => i)),
      })),
      answers: [],
      index: 0,
      phase: 'answering',
      pendingSelectedIndex: null,
      sessionKey: `${Date.now()}-${Math.random().toString(36).slice(2, 10)}`,
      startedAt: new Date().toISOString(),
    };
    persistSession();
  }

  function startSelectedMode(mode: typeof quizMode = quizMode) {
    const catName = categoryName(categoryId);
    if (mode === 'all') {
      startQuiz(shuffle(questions).slice(0, 10), 'all', `${catName}：全範囲10問`);
    } else if (mode === 'review') {
      const pool = questions.filter((q) => q.topicStatus === 'review');
      startQuiz(shuffle(pool).slice(0, 10), 'review', `${catName}：復習マークのみ`);
    } else if (mode === 'group') {
      const pool = questions.filter((q) => q.groupId === quizGroupId);
      startQuiz(pool, 'group', `${catName}：${groupName(quizGroupId)}`);
    } else if (mode === 'topic') {
      const pool = questions.filter((q) => q.topicId === quizTopicId);
      const topic = topics.find((t) => t.id === quizTopicId);
      startQuiz(pool, 'topic', `${catName}：${topic?.title ?? ''}`, quizTopicId);
    } else {
      const pool = questions.filter((q) => conditionMarks.includes(markOf(q)));
      const label = conditionMarks.map((m) => MARK_LABELS[m]).join('・');
      startQuiz(shuffle(pool).slice(0, 10), 'condition', `${catName}：${label}`);
    }
  }

  function resumeSession() {
    if (!savedSession) return;
    const valid = savedSession.questions.every((sq) => questionById.has(sq.questionId));
    if (!valid) {
      error = '保存されたセッションの問題が見つかりません。破棄してください。';
      return;
    }
    result = null;
    session = savedSession;
  }

  async function discardSession() {
    await api.deleteSession(categoryId);
    session = null;
    await loadAll();
  }

  const currentSessionQuestion = $derived(
    session ? questionById.get(session.questions[session.index]?.questionId) ?? null : null,
  );

  function selectChoice(originalIndex: number) {
    if (!session || session.phase !== 'answering') return;
    session.pendingSelectedIndex = originalIndex;
    persistSession();
  }

  async function submitAnswer() {
    if (!session || !currentSessionQuestion || session.pendingSelectedIndex === null) return;
    const q = currentSessionQuestion;
    const selected = session.pendingSelectedIndex;
    const isCorrect = selected === q.correctIndex;
    busy = true;
    try {
      await api.recordAnswer({
        questionId: q.id,
        isCorrect,
        resultKey: `${session.sessionKey}:${session.index}:${q.id}`,
      });
      session.answers = [
        ...session.answers.filter((a) => a.questionId !== q.id),
        { questionId: q.id, selectedIndex: selected, isCorrect },
      ];
      session.phase = 'feedback';
      // 印や復習マークを即時反映する
      q.recentResults = [...q.recentResults, isCorrect].slice(-3);
      q.answerCount += 1;
      if (!isCorrect) {
        q.topicStatus = 'review';
        const topic = content?.topics.find((t) => t.id === q.topicId);
        if (topic) topic.status = 'review';
      }
      await persistSession();
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      busy = false;
    }
  }

  async function nextQuestion() {
    if (!session) return;
    if (session.index + 1 < session.questions.length) {
      session.index += 1;
      session.phase = 'answering';
      session.pendingSelectedIndex = null;
      await persistSession();
    } else {
      await finishQuiz();
    }
  }

  async function finishQuiz() {
    if (!session) return;
    busy = true;
    try {
      const finished = session;
      const saved = await api.saveHistory({
        categoryId: finished.categoryId,
        mode: finished.mode,
        topicId: finished.topicId,
        targetLabel: finished.targetLabel,
        answers: finished.answers.map((a) => ({
          questionId: a.questionId,
          selectedIndex: a.selectedIndex,
        })),
      });
      await api.deleteSession(finished.categoryId);
      result = { session: finished, correct: saved.correctCount };
      session = null;
      await loadAll();
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      busy = false;
    }
  }

  function retryWrong() {
    if (!result) return;
    const wrongIds = result.session.answers.filter((a) => !a.isCorrect).map((a) => a.questionId);
    const pool = wrongIds
      .map((id) => questionById.get(id))
      .filter((q): q is Question => !!q);
    startQuiz(pool, 'retry_wrong', `再挑戦：${result.session.targetLabel}`);
  }

  // ---------- add question ----------

  let newQuestion = $state({
    topicId: '',
    prompt: '',
    code: '',
    choices: ['', '', '', ''],
    correctIndex: 0,
    explanation: '',
  });

  async function addQuestion(event: Event) {
    event.preventDefault();
    busy = true;
    try {
      const created = await api.createQuestion({
        categoryId,
        topicId: newQuestion.topicId || topics[0]?.id,
        prompt: newQuestion.prompt,
        code: newQuestion.code,
        choices: newQuestion.choices,
        correctIndex: newQuestion.correctIndex,
        explanation: newQuestion.explanation,
      });
      showAddQuestion = false;
      newQuestion = { topicId: '', prompt: '', code: '', choices: ['', '', '', ''], correctIndex: 0, explanation: '' };
      await loadAll();
      error = '';
      alert(`問題 ${created.id} を追加しました。`);
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      busy = false;
    }
  }

  const modeLabel = (mode: string) =>
    ({
      all: '全範囲',
      review: '復習マークのみ',
      group: '分野指定',
      topic: 'トピック指定',
      condition: '条件指定',
      retry_wrong: '再挑戦',
    })[mode] ?? mode;

  const formatDate = (iso: string) =>
    new Date(iso).toLocaleString('ja-JP', { dateStyle: 'medium', timeStyle: 'short' });
</script>

<header class="app-header">
  <nav class="segmented" aria-label="メインナビゲーション">
    <a href="#/topics" class:active={route.startsWith('#/topic')}>学習ノート</a>
    <a href="#/quiz" class:active={route === '#/quiz'}>
      クイズ{#if totalQuestionCount > 0}<span class="segmented-count">{totalQuestionCount}問</span>{/if}
    </a>
  </nav>
  <div class="top-actions">
    <a href="#/history" class:active={route === '#/history'}>履歴</a>
    {#if authEnabled && authenticated}
      <button class="link-button" onclick={logout}>ログアウト</button>
    {/if}
  </div>
</header>

<main class="container">
  {#if error}
    <div class="alert" role="alert">{error}</div>
  {/if}

  {#if loading}
    <p class="muted">読み込み中…</p>
  {:else if !authenticated}
    <section class="card login-card">
      <h1>ログイン</h1>
      <form onsubmit={login}>
        <label>
          パスワード
          <input type="password" bind:value={password} autocomplete="current-password" required />
        </label>
        <button class="primary" disabled={busy}>ログイン</button>
      </form>
    </section>
  {:else if route === '#/quiz'}
    <div class="category-cards" role="tablist" aria-label="カテゴリ">
      {#each categories as cat}
        <button
          class="category-card cat-{cat.id}"
          class:active={categoryId === cat.id}
          onclick={() => { categoryId = cat.id; session = null; result = null; }}
        >
          <span class="category-name">{cat.name}</span>
          <span class="category-meta">{categoryQuestionCount(cat.id)}問 ・ {categoryTopicCount(cat.id)}トピック</span>
        </button>
      {/each}
    </div>

    {#if session && currentSessionQuestion}
      {@const q = currentSessionQuestion}
      {@const sq = session.questions[session.index]}
      <section class="card quiz-card">
        <div class="quiz-meta">
          <span class="quiz-mode-label">{modeLabel(session.mode)}</span>
          <span>{session.index + 1} / {session.questions.length} 問</span>
        </div>
        <h1 class="quiz-title">{session.targetLabel}</h1>
        <div class="progress-bar">
          <div style="width: {((session.index + (session.phase === 'feedback' ? 1 : 0)) / session.questions.length) * 100}%"></div>
        </div>
        <p class="question-head">
          <span class="question-id">{q.id}</span>
          <span class="mark mark-{markOf(q)}">{MARK_LABELS[markOf(q)]}</span>
          <span class="question-topic">{q.topicTitle}</span>
        </p>
        <div class="question-prompt"><Markdown text={q.prompt} /></div>
        {#if q.code}
          <CodeBlock code={q.code} language={categoryId === 'rust' ? 'rust' : categoryId === 'cpp' ? 'cpp' : 'text'} />
        {/if}
        <div class="choices">
          {#each sq.choiceOrder as originalIndex, displayIndex}
            {@const selected = session.pendingSelectedIndex === originalIndex}
            {@const isCorrectChoice = originalIndex === q.correctIndex}
            <button
              class="choice"
              class:selected
              class:correct={session.phase === 'feedback' && isCorrectChoice}
              class:wrong={session.phase === 'feedback' && selected && !isCorrectChoice}
              disabled={session.phase === 'feedback'}
              onclick={() => selectChoice(originalIndex)}
            >
              <span class="choice-letter">{'ABCD'[displayIndex]}</span>
              <Markdown text={q.choices[originalIndex]} inline />
            </button>
          {/each}
        </div>
        {#if session.phase === 'answering'}
          <div class="actions">
            <button class="primary wide" disabled={session.pendingSelectedIndex === null || busy} onclick={submitAnswer}>
              回答する
            </button>
            <button class="subtle" onclick={discardSession}>中断して破棄</button>
          </div>
        {:else}
          {@const lastAnswer = session.answers.find((a) => a.questionId === q.id)}
          <div class="feedback {lastAnswer?.isCorrect ? 'ok' : 'ng'}">
            <strong>{lastAnswer?.isCorrect ? '正解' : '不正解'}</strong>
            <Markdown text={q.explanation} />
            <p class="feedback-topic">
              関連トピック:
              <a href="#/topic/{encodeURIComponent(q.topicId)}">{q.topicTitle}</a>
            </p>
          </div>
          <div class="actions">
            <button class="primary wide" disabled={busy} onclick={nextQuestion}>
              {session.index + 1 < session.questions.length ? '次の問題へ' : '結果を見る'}
            </button>
          </div>
        {/if}
      </section>
    {:else if result}
      <section class="card">
        <h1>結果</h1>
        <p class="score">{result.correct} / {result.session.questions.length} 問正解</p>
        <p class="muted">{result.session.targetLabel}</p>
        <ul class="result-list">
          {#each result.session.answers as answer}
            {@const q = questionById.get(answer.questionId)}
            <li>
              <span class={answer.isCorrect ? 'ok-text' : 'ng-text'}>{answer.isCorrect ? '○' : '×'}</span>
              <span class="question-id">{answer.questionId}</span>
              {#if q}
                <span class="mark mark-{markOf(q)}">{MARK_LABELS[markOf(q)]}</span>
                <a href="#/topic/{encodeURIComponent(q.topicId)}">{q.topicTitle}</a>
              {/if}
            </li>
          {/each}
        </ul>
        <div class="actions">
          {#if result.session.answers.some((a) => !a.isCorrect)}
            <button class="primary" onclick={retryWrong}>間違えた問題に再挑戦</button>
          {/if}
          <button onclick={() => (result = null)}>クイズトップへ</button>
        </div>
      </section>
    {:else}
      <div class="page-head">
        <p class="eyebrow">クイズ</p>
        <h1>{categoryName(categoryId)}</h1>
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
          <div class="distribution" aria-label="印の分布">
            {#each (['gold', 'silver', 'bronze', 'review', 'unanswered'] as Mark[]) as mark}
              {#if distribution[mark] > 0}
                <div
                  class="dist-segment dist-{mark}"
                  style="width: {(distribution[mark] / questions.length) * 100}%"
                  title="{MARK_LABELS[mark]} {distribution[mark]}問"
                ></div>
              {/if}
            {/each}
          </div>
          <ul class="legend">
            {#each (['gold', 'silver', 'bronze', 'review', 'unanswered'] as Mark[]) as mark}
              <li><span class="mark mark-{mark}">{MARK_LABELS[mark]}</span> {distribution[mark]}問</li>
            {/each}
          </ul>
          </section>

          <section class="card">
          <h2>カテゴリ別達成率</h2>
          <ul class="achievement-list">
            {#each categories as cat}
              {@const qs = (quiz?.questions ?? []).filter((q) => q.categoryId === cat.id)}
              <li>
                <span>{cat.name}</span>
                <span class="achievement-bar"><span style="width: {achievement(qs)}%"></span></span>
                <span>{qs.length === 0 ? '—' : `${achievement(qs)}%`}</span>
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
                <button class="primary" onclick={resumeSession}>途中から再開</button>
                <button onclick={discardSession}>破棄する</button>
              </div>
            </div>
          {/if}

          <div class="start-cards">
            <button class="start-card primary-card" onclick={() => startSelectedMode('all')}>
              <span class="start-title">全範囲10問</span>
              <span class="start-meta">{categoryName(categoryId)}からランダムに10問</span>
            </button>
            <button
              class="start-card"
              disabled={questions.filter((q) => q.topicStatus === 'review').length === 0}
              onclick={() => startSelectedMode('review')}
            >
              <span class="start-title">復習マークのみ</span>
              <span class="start-meta">
                復習したいトピックの問題 {questions.filter((q) => q.topicStatus === 'review').length}問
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
                {#each (['gold', 'silver', 'bronze', 'review', 'unanswered'] as Mark[]) as mark}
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
            <button class="primary" onclick={() => startSelectedMode()}>クイズ開始</button>
            <button onclick={() => (showAddQuestion = !showAddQuestion)}>問題を追加</button>
          </div>

          {#if showAddQuestion}
            <form class="form" onsubmit={addQuestion}>
              <h3>問題を追加（{categoryName(categoryId)}）</h3>
              <label>
                トピック
                <select bind:value={newQuestion.topicId} required>
                  <option value="">選択してください</option>
                  {#each topics as t}<option value={t.id}>{t.title}</option>{/each}
                </select>
              </label>
              <label>問題文（Markdown可）<textarea bind:value={newQuestion.prompt} rows="3" required></textarea></label>
              <label>コード（任意）<textarea bind:value={newQuestion.code} rows="5" class="mono"></textarea></label>
              {#each newQuestion.choices as _, i}
                <label>
                  選択肢{'ABCD'[i]}
                  <span class="choice-input">
                    <input type="radio" bind:group={newQuestion.correctIndex} value={i} /> 正解
                    <input bind:value={newQuestion.choices[i]} required />
                  </span>
                </label>
              {/each}
              <label>解説（Markdown可）<textarea bind:value={newQuestion.explanation} rows="4"></textarea></label>
              <button class="primary" disabled={busy}>追加する</button>
            </form>
          {/if}
          </section>

          <a class="row-card" href="#/history">
            <span>クイズ履歴</span>
            <span class="row-card-meta">{(quiz?.history ?? []).length}件 ›</span>
          </a>
      {/if}
    {/if}
  {:else if route === '#/history'}
    <section class="card">
      <h1>クイズ履歴</h1>
      {#if (quiz?.history ?? []).length === 0}
        <p class="muted">まだ履歴がありません。</p>
      {:else}
        <ul class="history-list">
          {#each quiz?.history ?? [] as h}
            <li>
              <details>
                <summary>
                  <span>{formatDate(h.createdAt)}</span>
                  <strong>{h.correctCount} / {h.totalQuestions}</strong>
                  <span>{h.targetLabel}</span>
                  <span class="muted">{modeLabel(h.mode)}</span>
                </summary>
                <ul class="result-list">
                  {#each h.answers as answer}
                    {@const q = questionById.get(answer.questionId)}
                    <li>
                      <span class={answer.isCorrect ? 'ok-text' : 'ng-text'}>{answer.isCorrect ? '○' : '×'}</span>
                      <span class="question-id">{answer.questionId}</span>
                      {#if q}<a href="#/topic/{encodeURIComponent(q.topicId)}">{q.topicTitle}</a>{/if}
                    </li>
                  {/each}
                </ul>
              </details>
            </li>
          {/each}
        </ul>
      {/if}
    </section>
  {:else if currentTopic}
    {@const topic = currentTopic}
    <p class="back-link"><a href="#/topics">← 一覧に戻る</a></p>
    <section class="card">
      <p class="eyebrow">
        {categoryName(topic.categoryId)}
        {#if topic.groupId} / {groupName(topic.groupId)}{/if}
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
            onchange={(e) => setTopicStatus(topic, (e.currentTarget as HTMLSelectElement).value)}
          >
            <option value="unmarked">未設定</option>
            <option value="understood">理解した</option>
            <option value="review">復習したい</option>
          </select>
        </label>
        <button onclick={() => startEdit(topic)}>編集</button>
        <button class="danger" onclick={() => deleteTopic(topic)}>削除</button>
      </div>

      {#if editingTopic}
        <form
          class="form"
          onsubmit={(e) => {
            e.preventDefault();
            saveEdit(topic);
          }}
        >
          <label>タイトル<input bind:value={editDraft.title} required /></label>
          <label>要約<textarea bind:value={editDraft.summary} rows="2"></textarea></label>
          <label>タグ（カンマ区切り）<input bind:value={editDraft.tags} /></label>
          <label>
            グループ
            <select bind:value={editDraft.groupId}>
              <option value="">（なし）</option>
              {#each (content?.groups ?? []).filter((g) => g.categoryId === topic.categoryId) as g}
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
        <button class="primary" onclick={() => saveMemo(topic)}>メモを保存</button>
      </div>

      {#if relatedQuestions.length > 0}
        <h2>関連問題（{relatedQuestions.length}問）</h2>
        <ul class="result-list">
          {#each relatedQuestions as q}
            <li>
              <span class="question-id">{q.id}</span>
              <span class="mark mark-{markOf(q)}">{MARK_LABELS[markOf(q)]}</span>
              <span class="muted">{q.answerCount}回回答</span>
            </li>
          {/each}
        </ul>
        <div class="actions">
          <button
            class="primary"
            onclick={() => {
              categoryId = topic.categoryId;
              location.hash = '#/quiz';
              startQuiz(relatedQuestions, 'topic', `${categoryName(topic.categoryId)}：${topic.title}`, topic.id);
            }}
          >
            このトピックでクイズ
          </button>
        </div>
      {/if}
    </section>
  {:else}
    <div class="category-cards" role="tablist" aria-label="カテゴリ">
      {#each categories as cat}
        <button
          class="category-card cat-{cat.id}"
          class:active={categoryId === cat.id}
          onclick={() => (categoryId = cat.id)}
        >
          <span class="category-name">{cat.name}</span>
          <span class="category-meta">{categoryTopicCount(cat.id)}トピック ・ {categoryQuestionCount(cat.id)}問</span>
        </button>
      {/each}
    </div>

    <div class="page-head">
      <p class="eyebrow">{categoryName(categoryId)}</p>
      <h1>理解した {understoodCount} / {topics.length} トピック</h1>
      <div class="progress-bar" aria-label="理解したトピックの割合">
        <div style="width: {topics.length === 0 ? 0 : (understoodCount / topics.length) * 100}%"></div>
      </div>
      {#if categories.find((c) => c.id === categoryId)?.note}
        <p class="muted">{categories.find((c) => c.id === categoryId)?.note}</p>
      {/if}
    </div>

    <a class="row-card quiz-link-card" href="#/quiz">
      <span>クイズで確認する</span>
      <span class="row-card-meta">{categoryQuestionCount(categoryId)}問 ›</span>
    </a>

    <section class="card list-card">
      <div class="list-header">
        <h2>トピック一覧</h2>
        <button class="primary" onclick={() => (showAddTopic = !showAddTopic)}>トピックを追加</button>
      </div>

      {#if showAddTopic}
        <form class="form" onsubmit={addTopic}>
          <label>タイトル<input bind:value={newTopic.title} required /></label>
          <label>要約<textarea bind:value={newTopic.summary} rows="2"></textarea></label>
          <label>タグ（カンマ区切り）<input bind:value={newTopic.tags} /></label>
          <label>
            グループ
            <select bind:value={newTopic.groupId}>
              <option value="">（新規グループ名を使う／なし）</option>
              {#each groups as g}<option value={g.id}>{g.name}</option>{/each}
            </select>
          </label>
          <label>新規グループ名（任意）<input bind:value={newTopic.groupName} /></label>
          <label>解説（Markdown可）<textarea bind:value={newTopic.body} rows="8"></textarea></label>
          <button class="primary" disabled={busy}>追加する</button>
        </form>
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
          <button class="chip" class:active={statusFilter === value} onclick={() => (statusFilter = value)}>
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
  {/if}
</main>
