<script lang="ts">
  import { marked } from 'marked';
  import DOMPurify from 'dompurify';
  import hljs from 'highlight.js/lib/core';
  import rust from 'highlight.js/lib/languages/rust';
  import cpp from 'highlight.js/lib/languages/cpp';
  import typescript from 'highlight.js/lib/languages/typescript';
  import ini from 'highlight.js/lib/languages/ini';
  import bash from 'highlight.js/lib/languages/bash';
  import json from 'highlight.js/lib/languages/json';

  hljs.registerLanguage('rust', rust);
  hljs.registerLanguage('cpp', cpp);
  hljs.registerLanguage('c++', cpp);
  hljs.registerLanguage('typescript', typescript);
  hljs.registerLanguage('ts', typescript);
  hljs.registerLanguage('toml', ini);
  hljs.registerLanguage('ini', ini);
  hljs.registerLanguage('bash', bash);
  hljs.registerLanguage('sh', bash);
  hljs.registerLanguage('json', json);

  let { text = '', inline = false }: { text?: string; inline?: boolean } = $props();

  const html = $derived.by(() => {
    const renderer = new marked.Renderer();
    renderer.code = ({ text: code, lang }) => {
      const language = (lang ?? '').trim().toLowerCase();
      let highlighted: string;
      if (language && hljs.getLanguage(language)) {
        highlighted = hljs.highlight(code, { language }).value;
      } else {
        highlighted = code
          .replace(/&/g, '&amp;')
          .replace(/</g, '&lt;')
          .replace(/>/g, '&gt;');
      }
      return `<pre class="code-block"><code class="hljs language-${language}">${highlighted}</code></pre>`;
    };
    const raw = inline
      ? marked.parseInline(text, { renderer }) as string
      : marked.parse(text, { renderer, breaks: true }) as string;
    return DOMPurify.sanitize(raw);
  });
</script>

{#if inline}
  <span class="markdown inline">{@html html}</span>
{:else}
  <div class="markdown">{@html html}</div>
{/if}
