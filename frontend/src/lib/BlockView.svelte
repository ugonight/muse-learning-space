<script lang="ts">
  import type { Block } from './types';
  import Markdown from './Markdown.svelte';
  import CodeBlock from './CodeBlock.svelte';
  import Diagram from './Diagram.svelte';

  let { block }: { block: Block } = $props();
</script>

{#if block.type === 'section'}
  <section class="block">
    {#if 'heading' in block && block.heading}<h3>{block.heading}</h3>{/if}
    <Markdown text={String(block.body ?? '')} />
  </section>
{:else if block.type === 'points'}
  <section class="block">
    {#if 'heading' in block && block.heading}<h3>{block.heading}</h3>{/if}
    <ul>
      {#each (block.items as string[]) ?? [] as item}
        <li><Markdown text={item} inline /></li>
      {/each}
    </ul>
  </section>
{:else if block.type === 'code'}
  <CodeBlock
    code={String(block.code ?? '')}
    language={String(block.language ?? '')}
    title={String(block.title ?? '')}
    caption={String(block.caption ?? '')}
  />
{:else if block.type === 'diagram'}
  <Diagram
    nodes={Array.isArray(block.nodes) ? block.nodes : []}
    arrows={Array.isArray(block.arrows) ? block.arrows : []}
    caption={String(block.caption ?? '')}
  />
{:else if block.type === 'compare'}
  <section class="block">
    <table class="compare-table">
      <thead>
        <tr><th></th><th>{block.leftLabel}</th><th>{block.rightLabel}</th></tr>
      </thead>
      <tbody>
        {#each (block.rows as { label: string; left: string; right: string }[]) ?? [] as row}
          <tr>
            <th>{row.label}</th>
            <td><Markdown text={row.left} inline /></td>
            <td><Markdown text={row.right} inline /></td>
          </tr>
        {/each}
      </tbody>
    </table>
  </section>
{:else if block.type === 'pitfalls'}
  <section class="block pitfalls">
    <h3>{('heading' in block && block.heading) || '間違えやすいポイント'}</h3>
    <ul>
      {#each (block.items as string[]) ?? [] as item}
        <li><Markdown text={item} inline /></li>
      {/each}
    </ul>
  </section>
{:else}
  <section class="block">
    <Markdown text={JSON.stringify(block)} />
  </section>
{/if}
