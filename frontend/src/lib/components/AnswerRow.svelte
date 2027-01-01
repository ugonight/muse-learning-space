<script lang="ts">
  import type { Question } from '../types';
  import MarkBadge from './MarkBadge.svelte';

  let {
    questionId,
    isCorrect,
    question,
    showMark = false,
  }: {
    questionId: string;
    isCorrect: boolean;
    question: Question | undefined;
    showMark?: boolean;
  } = $props();
</script>

<li>
  <span class={isCorrect ? 'ok-text' : 'ng-text'}>{isCorrect ? '○' : '×'}</span>
  <span class="question-id">{questionId}</span>
  {#if question}
    {#if showMark}<MarkBadge {question} />{/if}
    <a href="#/topic/{encodeURIComponent(question.topicId)}">{question.topicTitle}</a>
  {/if}
</li>
