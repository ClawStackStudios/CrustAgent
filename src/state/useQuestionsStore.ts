import { create } from 'zustand';

export interface QuestionItem {
  question: string;
  options: string[];
  is_multi_select: boolean;
}

export interface QuestionAnswer {
  question: string;
  selected: string[];
  custom_text: string | null;
  skipped: boolean;
}

export interface QuestionResolution {
  answers: QuestionAnswer[];
  skipped_all: boolean;
}

export interface PendingQuestionSnapshot {
  question_id: string;
  conversation_id: string;
  turn_id: string;
  tool_run_id: string;
  questions: QuestionItem[];
}

export const EMPTY_QUESTIONS: PendingQuestionSnapshot[] = [];

interface QuestionsState {
  pendingByConv: Record<string, PendingQuestionSnapshot[]>;
  addQuestion: (snap: PendingQuestionSnapshot) => void;
  removeQuestion: (convId: string, questionId: string) => void;
}

export const useQuestionsStore = create<QuestionsState>((set) => ({
  pendingByConv: {},
  addQuestion: (snap) =>
    set((s) => {
      const existing = s.pendingByConv[snap.conversation_id] ?? [];
      if (existing.some((q) => q.question_id === snap.question_id)) return s;
      return {
        pendingByConv: {
          ...s.pendingByConv,
          [snap.conversation_id]: [...existing, snap],
        },
      };
    }),
  removeQuestion: (convId, questionId) =>
    set((s) => ({
      pendingByConv: {
        ...s.pendingByConv,
        [convId]: (s.pendingByConv[convId] ?? []).filter((q) => q.question_id !== questionId),
      },
    })),
}));
