<script lang="ts">
  import { onMount } from 'svelte';
  import { api } from './lib/api';
  import type {
    ContentData, EditTopicDraft, Mark, NewQuestionDraft, NewTopicDraft,
    QuizData, Question, QuizMode, QuizSession, Topic,
  } from './lib/types';
  import { markOf, MARK_LABELS } from './lib/types';
  import { shuffle } from './lib/quiz-utils';
  import CategoryCards from './lib/components/CategoryCards.svelte';
  import HistoryList from './lib/components/HistoryList.svelte';
  import LoginForm from './lib/components/LoginForm.svelte';
  import ModeTabs from './lib/components/ModeTabs.svelte';
  import QuizHome from './lib/components/QuizHome.svelte';
  import QuizResult from './lib/components/QuizResult.svelte';
  import QuizSessionView from './lib/components/QuizSessionView.svelte';
  import TopicDetail from './lib/components/TopicDetail.svelte';
  import TopicList from './lib/components/TopicList.svelte';

  let loading = $state(true);
  let error = $state('');
  let authEnabled = $state(false);
  let authenticated = $state(true);
  let content = $state<ContentData | null>(null);
  let quiz = $state<QuizData | null>(null);
  let route = $state(location.hash || '#/topics');
  let categoryId = $state(localStorage.getItem('categoryId') ?? 'rust');
  let session = $state<QuizSession | null>(null);
  let result = $state<{ session: QuizSession; correct: number } | null>(null);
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
  const savedSession = $derived(
    (quiz?.sessions ?? []).find((s) => s.categoryId === categoryId)?.payload ?? null,
  );
  const currentSessionQuestion = $derived(
    session ? questionById.get(session.questions[session.index]?.questionId) ?? null : null,
  );

  $effect(() => {
    localStorage.setItem('categoryId', categoryId);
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

  async function login(password: string) {
    busy = true;
    try {
      await api.login(password);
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

  async function addTopic(draft: NewTopicDraft, done: () => void) {
    busy = true;
    try {
      const created = await api.createTopic({
        categoryId,
        groupId: draft.groupId || null,
        groupName: draft.groupName || null,
        title: draft.title,
        summary: draft.summary,
        tags: draft.tags.split(',').map((s) => s.trim()).filter(Boolean),
        body: draft.body,
      });
      done();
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

  async function saveMemo(topic: Topic, memo: string) {
    await api.updateTopicProgress(topic.id, { memo });
    topic.memo = memo;
  }

  async function saveEdit(topic: Topic, draft: EditTopicDraft, done: () => void) {
    await api.updateTopic(topic.id, {
      title: draft.title,
      summary: draft.summary,
      tags: draft.tags.split(',').map((s) => s.trim()).filter(Boolean),
      groupId: draft.groupId || null,
    });
    done();
    await loadAll();
  }

  async function deleteTopic(topic: Topic) {
    if (!confirm(`トピック「${topic.title}」を削除しますか？\n紐づくクイズ問題も削除されます。`)) return;
    await api.deleteTopic(topic.id);
    await loadAll();
    location.hash = '#/topics';
  }

  // ---------- quiz play ----------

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

  function startSelectedMode(
    mode: QuizMode,
    selection: { groupId: string; topicId: string; conditionMarks: Mark[] },
  ) {
    const catName = categoryName(categoryId);
    if (mode === 'all') {
      startQuiz(shuffle(questions).slice(0, 10), 'all', `${catName}：全範囲10問`);
    } else if (mode === 'review') {
      const pool = questions.filter((q) => q.topicStatus === 'review');
      startQuiz(shuffle(pool).slice(0, 10), 'review', `${catName}：復習マークのみ`);
    } else if (mode === 'group') {
      const pool = questions.filter((q) => q.groupId === selection.groupId);
      startQuiz(pool, 'group', `${catName}：${groupName(selection.groupId)}`);
    } else if (mode === 'topic') {
      const pool = questions.filter((q) => q.topicId === selection.topicId);
      const topic = topics.find((t) => t.id === selection.topicId);
      startQuiz(pool, 'topic', `${catName}：${topic?.title ?? ''}`, selection.topicId);
    } else {
      const pool = questions.filter((q) => selection.conditionMarks.includes(markOf(q)));
      const label = selection.conditionMarks.map((m) => MARK_LABELS[m]).join('・');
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

  async function addQuestion(draft: NewQuestionDraft, done: () => void) {
    busy = true;
    try {
      const created = await api.createQuestion({
        categoryId,
        topicId: draft.topicId || topics[0]?.id,
        prompt: draft.prompt,
        code: draft.code,
        choices: draft.choices,
        correctIndex: draft.correctIndex,
        explanation: draft.explanation,
      });
      done();
      await loadAll();
      error = '';
      alert(`問題 ${created.id} を追加しました。`);
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      busy = false;
    }
  }
</script>

<ModeTabs
  {route}
  {totalQuestionCount}
  showLogout={authEnabled && authenticated}
  onLogout={logout}
/>

<main class="container">
  {#if error}
    <div class="alert" role="alert">{error}</div>
  {/if}

  {#if loading}
    <p class="muted">読み込み中…</p>
  {:else if !authenticated}
    <LoginForm {busy} onLogin={login} />
  {:else if route === '#/quiz'}
    <CategoryCards
      {categories}
      {categoryId}
      topicCount={categoryTopicCount}
      questionCount={categoryQuestionCount}
      metaOrder="question-first"
      onSelect={(id) => { categoryId = id; session = null; result = null; }}
    />

    {#if session && currentSessionQuestion}
      <QuizSessionView
        {session}
        question={currentSessionQuestion}
        {categoryId}
        {busy}
        onSelectChoice={selectChoice}
        onSubmitAnswer={submitAnswer}
        onNextQuestion={nextQuestion}
        onDiscard={discardSession}
      />
    {:else if result}
      <QuizResult
        {result}
        {questionById}
        onRetryWrong={retryWrong}
        onClose={() => (result = null)}
      />
    {:else}
      <QuizHome
        categoryName={categoryName(categoryId)}
        {categories}
        {groups}
        {topics}
        {questions}
        allQuestions={quiz?.questions ?? []}
        answerEvents={(quiz?.answerEvents ?? []).filter((e) => e.categoryId === categoryId)}
        {savedSession}
        historyCount={(quiz?.history ?? []).length}
        {busy}
        onStart={startSelectedMode}
        onResume={resumeSession}
        onDiscard={discardSession}
        onAddQuestion={addQuestion}
      />
    {/if}
  {:else if route === '#/history'}
    <HistoryList history={quiz?.history ?? []} {questionById} />
  {:else if currentTopic}
    <TopicDetail
      topic={currentTopic}
      categoryName={categoryName(currentTopic.categoryId)}
      groupName={groupName(currentTopic.groupId)}
      groups={(content?.groups ?? []).filter((g) => g.categoryId === currentTopic.categoryId)}
      {relatedQuestions}
      onSetStatus={setTopicStatus}
      onSaveMemo={saveMemo}
      onSaveEdit={saveEdit}
      onDelete={deleteTopic}
      onStartQuiz={(topic, qs) => {
        categoryId = topic.categoryId;
        location.hash = '#/quiz';
        startQuiz(qs, 'topic', `${categoryName(topic.categoryId)}：${topic.title}`, topic.id);
      }}
    />
  {:else}
    <TopicList
      {categories}
      {categoryId}
      categoryName={categoryName(categoryId)}
      categoryNote={categories.find((c) => c.id === categoryId)?.note}
      {groups}
      {topics}
      topicCount={categoryTopicCount}
      questionCount={categoryQuestionCount}
      {busy}
      onSelectCategory={(id) => (categoryId = id)}
      onAddTopic={addTopic}
    />
  {/if}
</main>
