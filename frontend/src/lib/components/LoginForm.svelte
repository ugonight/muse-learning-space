<script lang="ts">
  let { busy, onLogin }: { busy: boolean; onLogin: (password: string) => void } = $props();
  let password = $state('');

  function submit(event: Event) {
    event.preventDefault();
    onLogin(password);
    password = '';
  }
</script>

<section class="card login-card">
  <h1>ログイン</h1>
  <form onsubmit={submit}>
    <label>
      パスワード
      <input type="password" bind:value={password} autocomplete="current-password" required />
    </label>
    <button class="primary" disabled={busy}>ログイン</button>
  </form>
</section>
