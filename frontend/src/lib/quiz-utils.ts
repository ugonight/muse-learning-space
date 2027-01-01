import type { AnswerEvent, Mark, Question } from './types';
import { markOf } from './types';

export const MARKS: Mark[] = ['gold', 'silver', 'bronze', 'review', 'unanswered'];

export function shuffle<T>(arr: T[]): T[] {
  const a = [...arr];
  for (let i = a.length - 1; i > 0; i--) {
    const j = Math.floor(Math.random() * (i + 1));
    [a[i], a[j]] = [a[j], a[i]];
  }
  return a;
}

export function distributionOf(questions: Question[]): Record<Mark, number> {
  const counts: Record<Mark, number> = { gold: 0, silver: 0, bronze: 0, review: 0, unanswered: 0 };
  for (const q of questions) counts[markOf(q)] += 1;
  return counts;
}

export function achievement(qs: Question[]): number {
  if (qs.length === 0) return 0;
  const score = qs.reduce((sum, q) => {
    const m = markOf(q);
    return sum + (m === 'gold' ? 3 : m === 'silver' ? 2 : m === 'bronze' ? 1 : 0);
  }, 0);
  return Math.round((score / (qs.length * 3)) * 100);
}

const dayKey = (d: Date) =>
  `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;

export interface QuizStats {
  todayCount: number;
  streak: number;
  trend: { date: string; label: string; total: number; rate: number }[];
}

export function quizStats(events: AnswerEvent[]): QuizStats {
  const today = dayKey(new Date());
  const todayCount = events.filter((e) => dayKey(new Date(e.createdAt)) === today).length;
  const days = new Set(events.map((e) => dayKey(new Date(e.createdAt))));
  let streak = 0;
  const cursor = new Date();
  if (!days.has(dayKey(cursor))) cursor.setDate(cursor.getDate() - 1);
  while (days.has(dayKey(cursor))) {
    streak += 1;
    cursor.setDate(cursor.getDate() - 1);
  }
  const trend: QuizStats['trend'] = [];
  for (let i = 13; i >= 0; i--) {
    const d = new Date();
    d.setDate(d.getDate() - i);
    const key = dayKey(d);
    const dayEvents = events.filter((e) => dayKey(new Date(e.createdAt)) === key);
    trend.push({
      date: key,
      label: `${d.getMonth() + 1}/${d.getDate()}`,
      total: dayEvents.length,
      rate: dayEvents.length
        ? Math.round((dayEvents.filter((e) => e.isCorrect).length / dayEvents.length) * 100)
        : 0,
    });
  }
  return { todayCount, streak, trend };
}

export function trendPointsOf(stats: QuizStats) {
  return stats.trend
    .map((d, i) => ({ x: 10 + i * (280 / 13), y: 90 - d.rate * 0.8, ...d }))
    .filter((d) => d.total > 0);
}

export const modeLabel = (mode: string) =>
  ({
    all: '全範囲',
    review: '復習マークのみ',
    group: '分野指定',
    topic: 'トピック指定',
    condition: '条件指定',
    retry_wrong: '再挑戦',
  })[mode] ?? mode;

export const formatDate = (iso: string) =>
  new Date(iso).toLocaleString('ja-JP', { dateStyle: 'medium', timeStyle: 'short' });

export const statusLabel = (s: string) =>
  s === 'understood' ? '理解した' : s === 'review' ? '復習したい' : '未設定';
