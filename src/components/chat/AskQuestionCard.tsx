import { useState } from 'react';
import { HelpCircle, Send, X } from 'lucide-react';
import type {
  PendingQuestionSnapshot,
  QuestionAnswer,
  QuestionResolution,
} from '../../state/useQuestionsStore';

interface AskQuestionCardProps {
  snapshot: PendingQuestionSnapshot;
  onResolve: (questionId: string, resolution: QuestionResolution) => Promise<void>;
}

export function AskQuestionCard({ snapshot, onResolve }: AskQuestionCardProps) {
  const [selected, setSelected] = useState<Record<number, string[]>>({});
  const [customText, setCustomText] = useState<Record<number, string>>({});
  const [submitting, setSubmitting] = useState(false);

  const toggleOption = (qIdx: number, opt: string, isMulti: boolean) => {
    setSelected((prev) => {
      const current = prev[qIdx] ?? [];
      if (!isMulti) return { ...prev, [qIdx]: [opt] };
      const next = current.includes(opt)
        ? current.filter((x) => x !== opt)
        : [...current, opt];
      return { ...prev, [qIdx]: next };
    });
  };

  const handleSubmit = async () => {
    if (submitting) return;
    setSubmitting(true);
    const answers: QuestionAnswer[] = snapshot.questions.map((q, idx) => {
      const sel = selected[idx] ?? [];
      const custom = (customText[idx] ?? '').trim();
      return {
        question: q.question,
        selected: sel,
        custom_text: custom || null,
        skipped: sel.length === 0 && !custom,
      };
    });
    try {
      await onResolve(snapshot.question_id, { answers, skipped_all: false });
    } finally {
      setSubmitting(false);
    }
  };

  const handleSkipAll = async () => {
    if (submitting) return;
    setSubmitting(true);
    try {
      await onResolve(snapshot.question_id, {
        answers: snapshot.questions.map((q) => ({
          question: q.question,
          selected: [],
          custom_text: null,
          skipped: true,
        })),
        skipped_all: true,
      });
    } finally {
      setSubmitting(false);
    }
  };

  return (
    <div className="mx-auto mb-3 max-w-3xl rounded-xl border border-sky-500/40 bg-[#131820] p-3.5 shadow-lg">
      <div className="mb-3 flex items-center justify-between gap-2 border-b border-[#262c36] pb-2">
        <div className="flex items-center gap-2 text-xs font-semibold text-sky-300">
          <HelpCircle className="h-4 w-4 shrink-0" />
          <span>CrustAgent needs clarification</span>
        </div>
        <button
          type="button"
          disabled={submitting}
          onClick={() => void handleSkipAll()}
          className="inline-flex items-center gap-1 rounded-md border border-[#262c36] px-2 py-0.5 text-[11px] text-slate-400 transition hover:border-slate-500 hover:text-slate-200 disabled:opacity-50"
        >
          <X className="h-3 w-3" />
          Skip
        </button>
      </div>

      <div className="space-y-4">
        {snapshot.questions.map((q, qIdx) => {
          const current = selected[qIdx] ?? [];
          return (
            <div key={qIdx} className="space-y-2">
              <div className="text-[13px] font-medium text-slate-100">
                {q.question}
                {q.is_multi_select && (
                  <span className="ml-2 font-mono text-[10px] text-slate-500">multi-select</span>
                )}
              </div>
              <div className="space-y-1.5">
                {q.options.map((opt, oIdx) => {
                  const active = current.includes(opt);
                  return (
                    <button
                      key={oIdx}
                      type="button"
                      disabled={submitting}
                      onClick={() => toggleOption(qIdx, opt, q.is_multi_select)}
                      className={`flex w-full items-center gap-2.5 rounded-lg border px-3 py-2 text-left text-xs transition ${
                        active
                          ? 'border-sky-400 bg-sky-500/15 text-slate-100'
                          : 'border-[#262c36] bg-[#0d1117] text-slate-300 hover:border-slate-500'
                      }`}
                    >
                      <span className="font-mono text-[10px] text-slate-500">{oIdx + 1}</span>
                      <span className="flex-1">{opt}</span>
                    </button>
                  );
                })}
              </div>
              <input
                type="text"
                disabled={submitting}
                value={customText[qIdx] ?? ''}
                onChange={(e) =>
                  setCustomText((prev) => ({ ...prev, [qIdx]: e.target.value }))
                }
                placeholder="Or write a custom answer…"
                className="w-full rounded-lg border border-[#262c36] bg-[#0d1117] px-3 py-1.5 text-xs text-slate-100 placeholder:text-slate-600 focus:border-sky-400 focus:outline-none"
              />
            </div>
          );
        })}
      </div>

      <div className="mt-3.5 flex justify-end border-t border-[#262c36] pt-2.5">
        <button
          type="button"
          disabled={submitting}
          onClick={() => void handleSubmit()}
          className="inline-flex items-center gap-1.5 rounded-md bg-sky-400 px-3 py-1.5 text-xs font-semibold text-slate-950 transition hover:bg-sky-300 disabled:opacity-50"
        >
          <Send className="h-3.5 w-3.5" />
          Submit
        </button>
      </div>
    </div>
  );
}
