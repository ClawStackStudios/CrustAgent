import { create } from 'zustand';

export type StepStatus = 'pending' | 'in_progress' | 'done' | 'skipped' | 'failed';

export interface StepItem {
  title: string;
  status: StepStatus;
}

export const EMPTY_STEPS: StepItem[] = [];

interface StepsState {
  byConv: Record<string, StepItem[]>;
  setSteps: (convId: string, steps: StepItem[]) => void;
  clearSteps: (convId: string) => void;
}

export const useStepsStore = create<StepsState>((set) => ({
  byConv: {},
  setSteps: (convId, steps) =>
    set((s) => ({ byConv: { ...s.byConv, [convId]: steps } })),
  clearSteps: (convId) =>
    set((s) => {
      if (!(convId in s.byConv)) return s;
      const next = { ...s.byConv };
      delete next[convId];
      return { byConv: next };
    }),
}));
