<script lang="ts">
  import type { Question, QuizSession } from '../types';
  import { modeLabel } from '../quiz-utils';
  import CodeBlock from '../CodeBlock.svelte';
  import Markdown from '../Markdown.svelte';
  import MarkBadge from './MarkBadge.svelte';

  let {
    session,
    question,
    categoryId,
    busy,
    onSelectChoice,
    onSubmitAnswer,
    onNextQuestion,
    onDiscard,
  }: {
    session: QuizSession;
    question: Question;
    categoryId: string;
    busy: boolean;
    onSelectChoice: (originalIndex: number) => void;
    onSubmitAnswer: () => void;
    onNextQuestion: () => void;
    onDiscard: () => void;
  } = $props();

  const sq = $derived(session.questions[session.index]);
  const lastAnswer = $derived(session.answers.find((a) => a.questionId === question.id));

  function choiceClass(originalIndex: number): string {
    const selected = session.pendingSelectedIndex === originalIndex;
    const isCorrectChoice = originalIndex === question.correctIndex;
    return [
      'choice',
      selected ? 'selected' : '',
      session.phase === 'feedback' && isCorrectChoice ? 'correct' : '',
      session.phase === 'feedback' && selected && !isCorrectChoice ? 'wrong' : '',
    ]
      .filter(Boolean)
      .join(' ');
  }
</script>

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
    <span class="question-id">{question.id}</span>
    <MarkBadge {question} />
    <span class="question-topic">{question.topicTitle}</span>
  </p>
  <div class="question-prompt"><Markdown text={question.prompt} /></div>
  {#if question.code}
    <CodeBlock code={question.code} language={categoryId === 'rust' ? 'rust' : categoryId === 'cpp' ? 'cpp' : 'text'} />
  {/if}
  <div class="choices">
    {#each sq.choiceOrder as originalIndex, displayIndex}
      <button
        class={choiceClass(originalIndex)}
        disabled={session.phase === 'feedback'}
        onclick={() => onSelectChoice(originalIndex)}
      >
        <span class="choice-letter">{'ABCD'[displayIndex]}</span>
        <Markdown text={question.choices[originalIndex]} inline />
      </button>
    {/each}
  </div>
  {#if session.phase === 'answering'}
    <div class="actions">
      <button class="primary wide" disabled={session.pendingSelectedIndex === null || busy} onclick={onSubmitAnswer}>
        回答する
      </button>
      <button class="subtle" onclick={onDiscard}>中断して破棄</button>
    </div>
  {:else}
    <div class="feedback {lastAnswer?.isCorrect ? 'ok' : 'ng'}">
      <strong>{lastAnswer?.isCorrect ? '正解' : '不正解'}</strong>
      <Markdown text={question.explanation} />
      <p class="feedback-topic">
        関連トピック:
        <a href="#/topic/{encodeURIComponent(question.topicId)}">{question.topicTitle}</a>
      </p>
    </div>
    <div class="actions">
      <button class="primary wide" disabled={busy} onclick={onNextQuestion}>
        {session.index + 1 < session.questions.length ? '次の問題へ' : '結果を見る'}
      </button>
    </div>
  {/if}
</section>
