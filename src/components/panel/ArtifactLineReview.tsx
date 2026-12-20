import { useMemo, useState } from 'react';
import { MessageSquarePlus, Plus, X } from 'lucide-react';
import {
  EMPTY_ARTIFACT_COMMENTS,
  useArtifactCommentsStore,
} from '../../state/useArtifactCommentsStore';

interface ArtifactLineReviewProps {
  conversationId: string;
  artifactId: string;
  filename: string;
  content: string;
}

export function ArtifactLineReview({
  conversationId,
  artifactId,
  filename,
  content,
}: ArtifactLineReviewProps) {
  const comments =
    useArtifactCommentsStore((s) => s.commentsByConv[conversationId]) ??
    EMPTY_ARTIFACT_COMMENTS;
  const addComment = useArtifactCommentsStore((s) => s.addComment);
  const removeComment = useArtifactCommentsStore((s) => s.removeComment);

  const [draftLine, setDraftLine] = useState<number | null>(null);
  const [draftText, setDraftText] = useState('');

  const lines = useMemo(() => content.split('\n'), [content]);

  const commentsByLine = useMemo(() => {
    const map = new Map<number, typeof comments>();
    for (const c of comments) {
      if (c.artifactId !== artifactId) continue;
      const list = map.get(c.lineNumber) ?? [];
      list.push(c);
      map.set(c.lineNumber, list);
    }
    return map;
  }, [comments, artifactId]);

  const submitComment = (lineNumber: number, lineText: string) => {
    const trimmed = draftText.trim();
    if (!trimmed) return;
    addComment(conversationId, {
      artifactId,
      filename,
      lineNumber,
      lineText,
      comment: trimmed,
    });
    setDraftText('');
    setDraftLine(null);
  };

  return (
    <div className="overflow-x-auto rounded-lg border border-[#262c36] bg-[#0b0f14] font-mono text-[11px] leading-5">
      <div className="flex items-center justify-between border-b border-[#262c36] bg-[#11161f] px-3 py-1.5 font-sans text-[11px] text-slate-400">
        <span className="flex items-center gap-1.5">
          <MessageSquarePlus className="h-3.5 w-3.5 text-sky-400" />
          Hover any line and click <strong className="text-sky-300">+</strong> to attach a comment for your next turn.
        </span>
      </div>
      <div className="divide-y divide-[#161c26]">
        {lines.map((line, idx) => {
          const lineNumber = idx + 1;
          const lineComments = commentsByLine.get(lineNumber) ?? [];
          const isEditing = draftLine === lineNumber;

          return (
            <div key={lineNumber} className="group">
              <div className="flex items-start hover:bg-[#151c27]">
                <div className="flex w-14 shrink-0 select-none items-center justify-end gap-1 border-r border-[#1f2633] pr-2 text-[10px] text-slate-500">
                  <button
                    type="button"
                    onClick={() => {
                      setDraftLine(isEditing ? null : lineNumber);
                      setDraftText('');
                    }}
                    title={`Comment on line ${lineNumber}`}
                    aria-label={`Comment on line ${lineNumber}`}
                    className={`flex h-4 w-4 items-center justify-center rounded bg-sky-500 text-white transition ${
                      isEditing || lineComments.length > 0
                        ? 'opacity-100'
                        : 'opacity-0 group-hover:opacity-100'
                    } hover:bg-sky-400`}
                  >
                    <Plus className="h-3 w-3" />
                  </button>
                  <span>{lineNumber}</span>
                </div>
                <pre className="min-w-0 flex-1 whitespace-pre-wrap break-words px-3 py-0.5 text-slate-200">
                  {line || ' '}
                </pre>
              </div>

              {lineComments.map((c) => (
                <div
                  key={c.id}
                  className="mx-3 my-1.5 flex items-start justify-between gap-2 rounded-md border border-sky-500/30 bg-sky-500/10 px-2.5 py-1.5 font-sans text-xs text-sky-100"
                >
                  <div className="min-w-0 flex-1">
                    <span className="mr-1.5 font-mono text-[10px] font-semibold text-sky-300">
                      L{c.lineNumber}
                    </span>
                    <span>{c.comment}</span>
                  </div>
                  <button
                    type="button"
                    onClick={() => removeComment(conversationId, c.id)}
                    title="Remove comment"
                    className="shrink-0 rounded p-0.5 text-sky-300 hover:bg-sky-500/20 hover:text-white"
                  >
                    <X className="h-3.5 w-3.5" />
                  </button>
                </div>
              ))}

              {isEditing && (
                <div className="mx-3 my-1.5 rounded-md border border-sky-500/40 bg-[#131924] p-2 font-sans">
                  <textarea
                    rows={2}
                    autoFocus
                    value={draftText}
                    onChange={(e) => setDraftText(e.target.value)}
                    onKeyDown={(e) => {
                      if (e.key === 'Enter' && !e.shiftKey) {
                        e.preventDefault();
                        submitComment(lineNumber, line);
                      } else if (e.key === 'Escape') {
                        setDraftLine(null);
                      }
                    }}
                    placeholder={`Add comment for line ${lineNumber}… (Enter to attach)`}
                    className="w-full resize-none rounded border border-[#262c36] bg-[#0b0f14] px-2 py-1.5 text-xs text-slate-100 placeholder-slate-500 focus:border-sky-400 focus:outline-none"
                  />
                  <div className="mt-1.5 flex items-center justify-end gap-1.5">
                    <button
                      type="button"
                      onClick={() => setDraftLine(null)}
                      className="rounded px-2 py-0.5 text-[11px] text-slate-400 hover:bg-[#1f2633] hover:text-slate-200"
                    >
                      Cancel
                    </button>
                    <button
                      type="button"
                      disabled={!draftText.trim()}
                      onClick={() => submitComment(lineNumber, line)}
                      className="rounded bg-sky-500 px-2.5 py-0.5 text-[11px] font-medium text-white hover:bg-sky-400 disabled:opacity-40"
                    >
                      Add Comment
                    </button>
                  </div>
                </div>
              )}
            </div>
          );
        })}
      </div>
    </div>
  );
}
