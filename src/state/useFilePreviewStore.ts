import { create } from 'zustand';
import { useBrainPanelStore } from './useBrainPanelStore';
import { useWorkbenchStore } from './useWorkbenchStore';

export interface WorkspaceFileTarget {
  relPath: string;
  line: number | null;
  nonce: number;
}

interface FilePreviewState {
  target: WorkspaceFileTarget | null;
  openWorkspaceFile: (relPath: string, line?: number | null) => void;
  clearTarget: () => void;
}

export const useFilePreviewStore = create<FilePreviewState>((set) => ({
  target: null,
  openWorkspaceFile: (relPath, line = null) => {
    const clean = relPath.trim().replace(/^\.\//, '');
    if (!clean || clean.startsWith('/') || clean.split('/').includes('..')) return;
    useBrainPanelStore.getState().setMode('files');
    useWorkbenchStore.getState().setRightPanelOpen(true);
    set((s) => ({
      target: {
        relPath: clean,
        line: typeof line === 'number' && Number.isFinite(line) && line > 0 ? Math.floor(line) : null,
        nonce: (s.target?.nonce ?? 0) + 1,
      },
    }));
  },
  clearTarget: () => set({ target: null }),
}));
