import { useState } from 'react';
import { Archive, ArchiveRestore, Check, Copy, X } from 'lucide-react';
import { formatIpcError } from '../../lib/ipc';
import { useWorkbenchStore } from '../../state/useWorkbenchStore';

export function ArchivedIdModal({
  conversationId,
  onClose,
}: {
  conversationId: string;
  onClose: () => void;
}) {
  const [copied, setCopied] = useState(false);

  const handleCopy = () => {
    void navigator.clipboard.writeText(conversationId).then(() => {
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1800);
    });
  };

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4 backdrop-blur-xs"
      onClick={onClose}
    >
      <div
        className="w-full max-w-md rounded-2xl border border-[#262c36] bg-[#131820] p-5 shadow-2xl"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="flex items-start justify-between gap-3">
          <div className="flex items-center gap-2 text-slate-100">
            <Archive className="h-4 w-4 text-sky-400" />
            <h2 className="text-sm font-semibold">Conversation archived</h2>
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label="Close"
            className="rounded-full p-1 text-slate-400 transition hover:bg-[#1f2838] hover:text-slate-100"
          >
            <X className="h-3.5 w-3.5" />
          </button>
        </div>

        <p className="mt-2 text-xs leading-relaxed text-slate-400">
          This chat is hidden from your sidebar and kept on disk. Save its ID below — archived
          chats cannot be browsed and must be recalled with this exact ID.
        </p>

        <div className="mt-3 flex items-center gap-2 rounded-2xl border border-[#262c36] bg-[#0d1117] px-3 py-2">
          <code className="min-w-0 flex-1 select-all truncate font-mono text-xs text-sky-200">
            {conversationId}
          </code>
          <button
            type="button"
            onClick={handleCopy}
            className="inline-flex shrink-0 items-center gap-1 rounded-full bg-sky-500/15 px-3 py-1 text-[11px] font-medium text-sky-200 transition hover:bg-sky-500/25"
          >
            {copied ? (
              <>
                <Check className="h-3 w-3 text-emerald-400" />
                <span className="text-emerald-300">Copied</span>
              </>
            ) : (
              <>
                <Copy className="h-3 w-3" />
                <span>Copy ID</span>
              </>
            )}
          </button>
        </div>

        <div className="mt-4 flex justify-end">
          <button
            type="button"
            onClick={onClose}
            className="rounded-full bg-[#212835] px-4 py-1.5 text-xs font-medium text-slate-100 transition hover:bg-[#2a3344]"
          >
            Done
          </button>
        </div>
      </div>
    </div>
  );
}

export function RecallByIdModal({ onClose }: { onClose: () => void }) {
  const recallArchivedConversation = useWorkbenchStore((s) => s.recallArchivedConversation);
  const [inputId, setInputId] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    const trimmed = inputId.trim();
    if (!trimmed) {
      setError('Paste an archived conversation ID.');
      return;
    }
    setBusy(true);
    setError(null);
    try {
      await recallArchivedConversation(trimmed);
      onClose();
    } catch (err) {
      setError(formatIpcError(err));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4 backdrop-blur-xs"
      onClick={onClose}
    >
      <form
        onSubmit={(e) => void handleSubmit(e)}
        className="w-full max-w-md rounded-2xl border border-[#262c36] bg-[#131820] p-5 shadow-2xl"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="flex items-start justify-between gap-3">
          <div className="flex items-center gap-2 text-slate-100">
            <ArchiveRestore className="h-4 w-4 text-sky-400" />
            <h2 className="text-sm font-semibold">Recall archived chat</h2>
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label="Close"
            className="rounded-full p-1 text-slate-400 transition hover:bg-[#1f2838] hover:text-slate-100"
          >
            <X className="h-3.5 w-3.5" />
          </button>
        </div>

        <p className="mt-2 text-xs text-slate-400">
          Enter the exact Conversation ID saved when the chat was archived.
        </p>

        <input
          type="text"
          value={inputId}
          onChange={(e) => setInputId(e.target.value)}
          placeholder="e.g. 550e8400-e29b-41d4-a716-446655440000"
          autoFocus
          className="mt-3 w-full rounded-full border border-[#262c36] bg-[#0d1117] px-3.5 py-2 font-mono text-xs text-slate-100 placeholder:text-slate-500 focus:border-sky-400 focus:outline-none"
        />

        {error && (
          <div className="mt-2 rounded-xl border border-red-500/30 bg-red-500/10 px-3 py-1.5 text-[11.5px] text-red-200">
            {error}
          </div>
        )}

        <div className="mt-4 flex justify-end gap-2">
          <button
            type="button"
            onClick={onClose}
            className="rounded-full px-3.5 py-1.5 text-xs text-slate-300 transition hover:bg-[#1f2838]"
          >
            Cancel
          </button>
          <button
            type="submit"
            disabled={busy}
            className="rounded-full bg-sky-500/20 px-4 py-1.5 text-xs font-medium text-sky-200 transition hover:bg-sky-500/30 disabled:opacity-50"
          >
            {busy ? 'Recalling…' : 'Recall'}
          </button>
        </div>
      </form>
    </div>
  );
}
