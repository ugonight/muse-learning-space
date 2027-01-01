<script lang="ts">
  import type { Question } from '../types';
  import { markOf, MARK_LABELS } from '../types';

  let { question }: { question: Question } = $props();
  const mark = $derived(markOf(question));
</script>

<span class="mark mark-{mark}">{MARK_LABELS[mark]}</span>
