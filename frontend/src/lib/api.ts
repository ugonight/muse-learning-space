async function request<T>(path: string, init?: RequestInit): Promise<T> {
  const res = await fetch(path, {
    headers: { 'Content-Type': 'application/json' },
    ...init,
  });
  const data = await res.json().catch(() => ({}));
  if (!res.ok) {
    throw new Error((data as { error?: string }).error ?? `HTTP ${res.status}`);
  }
  return data as T;
}

export const api = {
  authStatus: () => request<{ authEnabled: boolean; authenticated: boolean }>('/api/auth/status'),
  login: (password: string) =>
    request<{ ok: boolean }>('/api/auth/login', { method: 'POST', body: JSON.stringify({ password }) }),
  logout: () => request<{ ok: boolean }>('/api/auth/logout', { method: 'POST', body: '{}' }),
  content: () => request<import('./types').ContentData>('/api/content'),
  quizData: () => request<import('./types').QuizData>('/api/quiz/data'),
  createTopic: (body: unknown) =>
    request<{ id: string }>('/api/topics', { method: 'POST', body: JSON.stringify(body) }),
  updateTopic: (id: string, body: unknown) =>
    request<{ ok: boolean }>(`/api/topics/${encodeURIComponent(id)}`, {
      method: 'PUT',
      body: JSON.stringify(body),
    }),
  deleteTopic: (id: string) =>
    request<{ ok: boolean }>(`/api/topics/${encodeURIComponent(id)}`, { method: 'DELETE' }),
  updateTopicProgress: (id: string, body: { status?: string; memo?: string }) =>
    request<{ ok: boolean }>(`/api/topics/${encodeURIComponent(id)}/progress`, {
      method: 'PUT',
      body: JSON.stringify(body),
    }),
  createQuestion: (body: unknown) =>
    request<{ id: string }>('/api/quiz/questions', { method: 'POST', body: JSON.stringify(body) }),
  recordAnswer: (body: { questionId: string; isCorrect: boolean; resultKey: string }) =>
    request<{ ok: boolean; duplicate?: boolean }>('/api/quiz/answer', {
      method: 'POST',
      body: JSON.stringify(body),
    }),
  saveHistory: (body: unknown) =>
    request<{ id: number; totalQuestions: number; correctCount: number }>('/api/quiz/history', {
      method: 'POST',
      body: JSON.stringify(body),
    }),
  saveSession: (categoryId: string, payload: unknown) =>
    request<{ ok: boolean }>(`/api/quiz/sessions/${encodeURIComponent(categoryId)}`, {
      method: 'PUT',
      body: JSON.stringify({ payload }),
    }),
  deleteSession: (categoryId: string) =>
    request<{ ok: boolean }>(`/api/quiz/sessions/${encodeURIComponent(categoryId)}`, {
      method: 'DELETE',
    }),
};
