import { create } from 'zustand';

export interface PtySnapshot {
  pty_id: string;
  workspace_id: string;
  conversation_id: string | null;
  shell: string;
  cwd: string;
  cols: number;
  rows: number;
  alive: boolean;
  started_at: string;
  replay_b64: string;
}

type OutputListener = (dataB64: string) => void;
const listeners = new Map<string, Set<OutputListener>>();

export function subscribePtyOutput(ptyId: string, fn: OutputListener): () => void {
  let set = listeners.get(ptyId);
  if (!set) {
    set = new Set();
    listeners.set(ptyId, set);
  }
  set.add(fn);
  return () => {
    set?.delete(fn);
    if (set && set.size === 0) listeners.delete(ptyId);
  };
}

export function dispatchPtyOutput(ptyId: string, dataB64: string): void {
  const set = listeners.get(ptyId);
  if (!set) return;
  for (const fn of set) fn(dataB64);
}

interface PtyStoreState {
  ptysById: Record<string, PtySnapshot>;
  upsertPty: (snap: PtySnapshot) => void;
  markExited: (ptyId: string) => void;
  removePty: (ptyId: string) => void;
  hydratePtys: (snaps: PtySnapshot[]) => void;
}

export const usePtyStore = create<PtyStoreState>((set) => ({
  ptysById: {},
  upsertPty: (snap) =>
    set((s) => ({ ptysById: { ...s.ptysById, [snap.pty_id]: snap } })),
  markExited: (ptyId) =>
    set((s) => {
      const existing = s.ptysById[ptyId];
      if (!existing) return s;
      return {
        ptysById: { ...s.ptysById, [ptyId]: { ...existing, alive: false } },
      };
    }),
  removePty: (ptyId) =>
    set((s) => {
      const next = { ...s.ptysById };
      delete next[ptyId];
      return { ptysById: next };
    }),
  hydratePtys: (snaps) =>
    set((s) => {
      const next = { ...s.ptysById };
      for (const snap of snaps) next[snap.pty_id] = snap;
      return { ptysById: next };
    }),
}));
