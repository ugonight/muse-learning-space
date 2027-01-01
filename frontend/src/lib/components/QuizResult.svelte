<script lang="ts">
  import type { Question, QuizSession } from '../types';
  import AnswerRow from './AnswerRow.svelte';

  let {
    result,
    questionById,
    onRetryWrong,
    onClose,
  }: {
    result: { session: QuizSession; correct: number };
    questionById: Map<string, Question>;
    onRetryWrong: () => void;
    onClose: () => void;
  } = $props();
</script>

<section class="card">
  <h1>結果</h1>
  <p class="score">{result.correct} / {result.session.questions.length} 問正解</p>
  <p class="muted">{result.session.targetLabel}</p>
  <ul class="result-list">
    {#each result.session.answers as answer}
      <AnswerRow
        questionId={answer.questionId}
        isCorrect={answer.isCorrect}
        question={questionById.get(answer.questionId)}
        showMark
      />
    {/each}
  </ul>
  <div class="actions">
    {#if result.session.answers.some((a) => !a.isCorrect)}
      <button class="primary" onclick={onRetryWrong}>間違えた問題に再挑戦</button>
    {/if}
    <button onclick={onClose}>クイズトップへ</button>
  </div>
</section>
