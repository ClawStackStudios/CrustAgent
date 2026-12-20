import { create } from 'zustand';
import type { ArtifactLineComment } from '../lib/types';

export const EMPTY_ARTIFACT_COMMENTS: ArtifactLineComment[] = [];

interface ArtifactCommentsState {
  commentsByConv: Record<string, ArtifactLineComment[]>;
  addComment: (
    conversationId: string,
    entry: Omit<ArtifactLineComment, 'id'>,
  ) => void;
  removeComment: (conversationId: string, commentId: string) => void;
  clearComments: (conversationId: string) => void;
}

export const useArtifactCommentsStore = create<ArtifactCommentsState>((set) => ({
  commentsByConv: {},

  addComment: (conversationId, entry) => {
    const id = `${entry.artifactId}:L${entry.lineNumber}:${Date.now()}`;
    set((s) => {
      const prev = s.commentsByConv[conversationId] ?? [];
      return {
        commentsByConv: {
          ...s.commentsByConv,
          [conversationId]: [...prev, { ...entry, id }],
        },
      };
    });
  },

  removeComment: (conversationId, commentId) => {
    set((s) => {
      const prev = s.commentsByConv[conversationId] ?? [];
      return {
        commentsByConv: {
          ...s.commentsByConv,
          [conversationId]: prev.filter((c) => c.id !== commentId),
        },
      };
    });
  },

  clearComments: (conversationId) => {
    set((s) => {
      if (!s.commentsByConv[conversationId]?.length) return s;
      const next = { ...s.commentsByConv };
      delete next[conversationId];
      return { commentsByConv: next };
    });
  },
}));

/** Formats pending line comments into a structured markdown block prepended to the next user turn. */
export function formatArtifactCommentsPrefix(comments: ArtifactLineComment[]): string {
  if (comments.length === 0) return '';
  const blocks = comments.map((c) => {
    const snippet = c.lineText.trim().slice(0, 140);
    return `> **[\`${c.filename}:L${c.lineNumber}\`]** \`${snippet}\`\n> Comment: ${c.comment.trim()}`;
  });
  return `### Artifact Line Comments\n${blocks.join('\n\n')}\n\n---\n\n`;
}
