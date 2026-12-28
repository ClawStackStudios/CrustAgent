import { isValidElement, type ReactNode, useState } from 'react';
import { AlertCircle, Check, ChevronDown, ChevronUp, Copy, WrapText } from 'lucide-react';

const COLLAPSE_THRESHOLD_LINES = 12;
const PREVIEW_LINES = 7;

/** Recursively extracts plain text from rehype-highlighted React nodes. */
export function extractNodeText(node: ReactNode): string {
  if (node === null || node === undefined || typeof node === 'boolean') return '';
  if (typeof node === 'string' || typeof node === 'number') return String(node);
  if (Array.isArray(node)) return node.map(extractNodeText).join('');
  if (isValidElement<{ children?: ReactNode }>(node)) {
    return extractNodeText(node.props.children);
  }
  return '';
}

interface CodeBlockProps {
  language?: string;
  rawText: string;
  children: ReactNode;
}

export function CodeBlock({ language, rawText, children }: CodeBlockProps) {
  const [copyState, setCopyState] = useState<'idle' | 'done' | 'failed'>('idle');
  const [wrapped, setWrapped] = useState(false);
  const [expanded, setExpanded] = useState(false);

  const lineCount = rawText ? rawText.split('\n').length : 0;
  const isCollapsible = lineCount > COLLAPSE_THRESHOLD_LINES;
  const hiddenLines = lineCount - PREVIEW_LINES;

  const handleCopy = () => {
    void navigator.clipboard
      .writeText(rawText)
      .then(() => {
        setCopyState('done');
        window.setTimeout(() => setCopyState('idle'), 1500);
      })
      .catch(() => {
        setCopyState('failed');
        window.setTimeout(() => setCopyState('idle'), 1800);
      });
  };

  return (
    <div className="group my-2.5 overflow-hidden rounded-2xl border border-[#262c36] bg-[#0d1117]">
      {/* Calm pillbox header bar */}
      <div className="flex items-center justify-between gap-2 border-b border-[#1f2633] bg-[#121721] px-3 py-1.5">
        <span className="font-mono text-[10.5px] font-medium uppercase tracking-wider text-slate-400">
          {language || 'code'}
          {lineCount > 1 && (
            <span className="ml-1.5 font-normal normal-case tracking-normal text-slate-500">
              {lineCount} lines
            </span>
          )}
        </span>

        <div className="flex items-center gap-1">
          <button
            type="button"
            aria-pressed={wrapped}
            onClick={() => setWrapped((v) => !v)}
            title={wrapped ? 'Disable line wrap' : 'Enable line wrap'}
            className={`inline-flex items-center gap-1 rounded-full px-2 py-0.5 text-[10.5px] font-medium transition ${
              wrapped
                ? 'bg-[#1f2838] text-sky-300 ring-1 ring-sky-400/30'
                : 'text-slate-400 hover:bg-[#1a2230] hover:text-slate-100'
            }`}
          >
            <WrapText className="h-3 w-3" />
            <span>Wrap</span>
          </button>

          <button
            type="button"
            onClick={handleCopy}
            title={copyState === 'done' ? 'Copied' : copyState === 'failed' ? 'Copy failed' : 'Copy code'}
            aria-label={copyState === 'done' ? 'Copied' : copyState === 'failed' ? 'Copy failed' : 'Copy code'}
            className="inline-flex items-center gap-1 rounded-full px-2 py-0.5 text-[10.5px] font-medium text-slate-400 transition hover:bg-[#1a2230] hover:text-slate-100"
          >
            {copyState === 'done' ? (
              <>
                <Check className="h-3 w-3 text-emerald-400" />
                <span className="text-emerald-300">Copied</span>
              </>
            ) : copyState === 'failed' ? (
              <>
                <AlertCircle className="h-3 w-3 text-red-400" />
                <span className="text-red-300">Failed</span>
              </>
            ) : (
              <>
                <Copy className="h-3 w-3" />
                <span>Copy</span>
              </>
            )}
          </button>
        </div>
      </div>

      {/* Code viewport */}
      <pre
        style={isCollapsible && !expanded ? { maxHeight: `${PREVIEW_LINES * 1.625 + 1.2}rem` } : undefined}
        className={`overflow-auto p-3 font-mono text-xs leading-relaxed text-slate-200 ${
          wrapped ? 'whitespace-pre-wrap break-words' : 'whitespace-pre'
        } ${isCollapsible && !expanded ? 'overflow-hidden' : ''}`}
      >
        {children}
      </pre>

      {/* Expand / collapse toggle for long code blocks */}
      {isCollapsible && (
        <div className="flex justify-center border-t border-[#1f2633] bg-[#0f141d]/80 py-1">
          <button
            type="button"
            onClick={() => setExpanded((v) => !v)}
            className="inline-flex items-center gap-1 rounded-full px-2.5 py-0.5 text-[10.5px] font-medium text-slate-400 transition hover:bg-[#1a2230] hover:text-slate-100"
          >
            {expanded ? (
              <>
                <ChevronUp className="h-3 w-3" />
                <span>Collapse</span>
              </>
            ) : (
              <>
                <ChevronDown className="h-3 w-3" />
                <span>Show {hiddenLines} more lines</span>
              </>
            )}
          </button>
        </div>
      )}
    </div>
  );
}
