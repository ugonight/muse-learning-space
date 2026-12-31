<script lang="ts">
  import hljs from 'highlight.js/lib/core';
  import rust from 'highlight.js/lib/languages/rust';
  import cpp from 'highlight.js/lib/languages/cpp';
  import typescript from 'highlight.js/lib/languages/typescript';
  import ini from 'highlight.js/lib/languages/ini';

  if (!hljs.getLanguage('rust')) hljs.registerLanguage('rust', rust);
  if (!hljs.getLanguage('cpp')) hljs.registerLanguage('cpp', cpp);
  if (!hljs.getLanguage('typescript')) hljs.registerLanguage('typescript', typescript);
  if (!hljs.getLanguage('toml')) hljs.registerLanguage('toml', ini);

  let {
    code = '',
    language = '',
    title = '',
    caption = '',
  }: { code?: string; language?: string; title?: string; caption?: string } = $props();

  const highlighted = $derived.by(() => {
    const lang = language.trim().toLowerCase();
    if (lang && hljs.getLanguage(lang)) {
      return hljs.highlight(code, { language: lang }).value;
    }
    return code.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
  });
</script>

<figure class="code-figure">
  {#if title}<figcaption class="code-title">{title}</figcaption>{/if}
  <pre class="code-block"><code class="hljs">{@html highlighted}</code></pre>
  {#if caption}<figcaption class="code-caption">{caption}</figcaption>{/if}
</figure>
