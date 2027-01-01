<script lang="ts">
  import type { HistoryEntry, Question } from '../types';
  import { formatDate, modeLabel } from '../quiz-utils';
  import AnswerRow from './AnswerRow.svelte';

  let {
    history,
    questionById,
  }: {
    history: HistoryEntry[];
    questionById: Map<string, Question>;
  } = $props();
</script>

<section class="card">
  <h1>クイズ履歴</h1>
  {#if history.length === 0}
    <p class="muted">まだ履歴がありません。</p>
  {:else}
    <ul class="history-list">
      {#each history as h}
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
                <AnswerRow
                  questionId={answer.questionId}
                  isCorrect={answer.isCorrect}
                  question={questionById.get(answer.questionId)}
                />
              {/each}
            </ul>
          </details>
        </li>
      {/each}
    </ul>
  {/if}
</section>
