<script lang="ts">
  import type { Mark } from '../types';
  import { MARK_LABELS } from '../types';
  import { MARKS } from '../quiz-utils';

  let {
    distribution,
    total,
  }: {
    distribution: Record<Mark, number>;
    total: number;
  } = $props();
</script>

<div class="distribution" aria-label="印の分布">
  {#each MARKS as mark}
    {#if distribution[mark] > 0}
      <div
        class="dist-segment dist-{mark}"
        style="width: {(distribution[mark] / total) * 100}%"
        title="{MARK_LABELS[mark]} {distribution[mark]}問"
      ></div>
    {/if}
  {/each}
</div>
<ul class="legend">
  {#each MARKS as mark}
    <li><span class="mark mark-{mark}">{MARK_LABELS[mark]}</span> {distribution[mark]}問</li>
  {/each}
</ul>
