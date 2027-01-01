export type TopicStatus = 'unmarked' | 'understood' | 'review';

export interface Category {
  id: string;
  name: string;
  note: string;
  sortOrder: number;
  questionIdPrefix: string;
}

export interface Group {
  id: string;
  categoryId: string;
  name: string;
  sortOrder: number;
}

export interface DiagramNode {
  label: string;
  sub?: string;
  tone?: 'ok' | 'ng' | 'accent';
}

export type Block =
  | { type: 'section'; heading?: string; body: string }
  | { type: 'points'; heading?: string; items: string[] }
  | { type: 'code'; language?: string; title?: string; code: string; caption?: string }
  | { type: 'diagram'; caption?: string; nodes: DiagramNode[]; arrows?: string[] }
  | { type: 'compare'; leftLabel: string; rightLabel: string; rows: { label: string; left: string; right: string }[] }
  | { type: 'pitfalls'; heading?: string; items: string[] }
  | { type: string; [key: string]: unknown };

export interface Topic {
  id: string;
  categoryId: string;
  groupId: string | null;
  title: string;
  summary: string;
  tags: string[];
  blocks: Block[];
  extra: Record<string, unknown>;
  sortOrder: number;
  source: string;
  status: TopicStatus;
  memo: string;
}

export interface ContentData {
  categories: Category[];
  groups: Group[];
  topics: Topic[];
}

export interface Question {
  id: string;
  categoryId: string;
  topicId: string;
  groupId: string | null;
  prompt: string;
  code: string;
  choices: string[];
  correctIndex: number;
  explanation: string;
  extra: Record<string, unknown>;
  topicTitle: string;
  topicStatus: TopicStatus;
  recentResults: boolean[];
  answerCount: number;
}

export interface HistoryAnswer {
  questionId: string;
  topicId: string;
  selectedIndex: number;
  correctIndex: number;
  isCorrect: boolean;
}

export interface HistoryEntry {
  id: number;
  categoryId: string;
  mode: string;
  topicId: string | null;
  targetLabel: string;
  totalQuestions: number;
  correctCount: number;
  answers: HistoryAnswer[];
  createdAt: string;
}

export interface AnswerEvent {
  categoryId: string;
  questionId: string | null;
  isCorrect: boolean;
  createdAt: string;
}

export interface QuizSessionQuestion {
  questionId: string;
  choiceOrder: number[];
}

export interface QuizSessionAnswer {
  questionId: string;
  selectedIndex: number; // original choice index
  isCorrect: boolean;
}

export interface QuizSession {
  categoryId: string;
  mode: string;
  targetLabel: string;
  topicId: string | null;
  questions: QuizSessionQuestion[];
  answers: QuizSessionAnswer[];
  index: number;
  phase: 'answering' | 'feedback';
  pendingSelectedIndex: number | null; // original choice index, not yet submitted
  sessionKey: string;
  startedAt: string;
}

export interface QuizData {
  questions: Question[];
  history: HistoryEntry[];
  sessions: { categoryId: string; payload: QuizSession; updatedAt: string }[];
  answerEvents: AnswerEvent[];
}

export type Mark = 'gold' | 'silver' | 'bronze' | 'review' | 'unanswered';

export function markOf(q: Question): Mark {
  if (q.answerCount === 0) return 'unanswered';
  const correct = q.recentResults.filter(Boolean).length;
  if (correct >= 3) return 'gold';
  if (correct === 2) return 'silver';
  if (correct === 1) return 'bronze';
  return 'review';
}

export const MARK_LABELS: Record<Mark, string> = {
  gold: '金',
  silver: '銀',
  bronze: '銅',
  review: '要復習',
  unanswered: '未回答',
};

export interface NewTopicDraft {
  title: string;
  summary: string;
  tags: string;
  groupId: string;
  groupName: string;
  body: string;
}

export interface NewQuestionDraft {
  topicId: string;
  prompt: string;
  code: string;
  choices: string[];
  correctIndex: number;
  explanation: string;
}

export interface EditTopicDraft {
  title: string;
  summary: string;
  tags: string;
  groupId: string;
}

export type QuizMode = 'all' | 'review' | 'group' | 'topic' | 'condition';
