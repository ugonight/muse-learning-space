<script lang="ts">
  import type { DiagramNode } from './types';

  // Pure renderer: node/arrow text comes from the content data
  // (content/<category>/topics/*.md diagram blocks), not from code.
  let {
    nodes = [],
    arrows = [],
    caption = '',
  }: { nodes?: DiagramNode[]; arrows?: string[]; caption?: string } = $props();
</script>

<figure class="diagram">
  {#if nodes.length > 0}
    <div class="diagram-flow">
      {#each nodes as node, i}
        {#if i > 0}<span class="diagram-arrow">{arrows[i - 1] ?? '→'}</span>{/if}
        <div class="diagram-node {node.tone ?? ''}">
          <div class="diagram-label">{node.label}</div>
          {#if node.sub}<div class="diagram-sub">{node.sub}</div>{/if}
        </div>
      {/each}
    </div>
  {/if}
  {#if caption}<figcaption class="diagram-caption">{caption}</figcaption>{/if}
</figure>
