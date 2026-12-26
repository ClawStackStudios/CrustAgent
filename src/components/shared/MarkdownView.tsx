import { memo, useRef, useState } from 'react';
import ReactMarkdown from 'react-markdown';
import remarkGfm from 'remark-gfm';
import rehypeHighlight from 'rehype-highlight';
import { Check, Copy } from 'lucide-react';
import { CodeBlock, extractNodeText } from './CodeBlock';
import { MermaidBlock } from './MermaidBlock';
import { useFilePreviewStore } from '../../state/useFilePreviewStore';

interface WorkspacePathRef {
  relPath: string;
  line: number | null;
}

const WORKSPACE_PATH_RE = /^(?:\.\/)?([A-Za-z0-9_.-]+(?:\/[A-Za-z0-9_.-]+)+\.[A-Za-z0-9]+)(?::(\d+)(?:-\d+)?|#L(\d+)(?:-L?\d+)?)?$/;

function parseWorkspacePathRef(raw: string): WorkspacePathRef | null {
  const trimmed = raw.trim();
  if (!trimmed || trimmed.includes('://') || trimmed.includes('\\') || trimmed.startsWith('/')) {
    return null;
  }
  const match = WORKSPACE_PATH_RE.exec(trimmed);
  if (!match) return null;
  const relPath = match[1];
  if (relPath.split('/').some((seg) => seg === '..' || seg === '.')) return null;
  const lineStr = match[2] ?? match[3] ?? null;
  const line = lineStr ? Number.parseInt(lineStr, 10) : null;
  return { relPath, line: line && Number.isFinite(line) && line > 0 ? line : null };
}

interface MarkdownViewProps {
  content: string;
  isStreaming?: boolean;
  className?: string;
}

function safeUrlTransform(url: string): string {
  const trimmed = url.trim();
  if (
    trimmed.startsWith('http://') ||
    trimmed.startsWith('https://') ||
    trimmed.startsWith('mailto:') ||
    trimmed.startsWith('#') ||
    parseWorkspacePathRef(trimmed) !== null
  ) {
    return trimmed;
  }
  return '';
}

function quoteTsvCell(raw: string): string {
  const normalized = raw.replace(/\r?\n/g, '\n').trim();
  if (/[\t\r\n"]/.test(normalized)) {
    return `"${normalized.replace(/"/g, '""')}"`;
  }
  return normalized;
}

function CopyableTable({ children }: { children: React.ReactNode }) {
  const tableRef = useRef<HTMLTableElement | null>(null);
  const [copied, setCopied] = useState(false);

  const handleCopyTsv = () => {
    const table = tableRef.current;
    if (!table) return;
    const lines = Array.from(table.querySelectorAll('tr')).map((row) =>
      Array.from(row.querySelectorAll('th, td'))
        .map((cell) => quoteTsvCell((cell as HTMLElement).innerText ?? cell.textContent ?? ''))
        .join('\t'),
    );
    void navigator.clipboard.writeText(lines.join('\n')).then(() => {
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1500);
    });
  };

  return (
    <div className="group relative my-2.5 overflow-hidden rounded-2xl border border-[#262c36]">
      <button
        type="button"
        onClick={handleCopyTsv}
        title={copied ? 'Copied TSV' : 'Copy table as TSV'}
        aria-label={copied ? 'Copied TSV' : 'Copy table as TSV'}
        className="absolute right-2 top-1.5 z-10 inline-flex items-center gap-1 rounded-full border border-[#262c36] bg-[#161b22]/95 px-2 py-0.5 text-[10px] font-medium text-slate-300 opacity-0 transition hover:text-white group-hover:opacity-100 focus:opacity-100"
      >
        {copied ? (
          <>
            <Check className="h-2.5 w-2.5 text-emerald-400" />
            <span className="text-emerald-300">Copied</span>
          </>
        ) : (
          <>
            <Copy className="h-2.5 w-2.5" />
            <span>TSV</span>
          </>
        )}
      </button>
      <div className="overflow-x-auto">
        <table ref={tableRef} className="w-full border-collapse text-left text-xs">
          {children}
        </table>
      </div>
    </div>
  );
}

export const MarkdownView = memo(function MarkdownView({
  content,
  isStreaming = false,
  className = '',
}: MarkdownViewProps) {
  return (
    <div className={`crust-md space-y-2.5 text-[13.5px] leading-relaxed text-slate-200 ${className}`}>
      <ReactMarkdown
        remarkPlugins={[remarkGfm]}
        rehypePlugins={[rehypeHighlight]}
        urlTransform={safeUrlTransform}
        components={{
          h1: ({ children }) => (
            <h1 className="border-b border-[#262c36] pb-1.5 text-lg font-semibold text-slate-100">
              {children}
            </h1>
          ),
          h2: ({ children }) => (
            <h2 className="pt-2 text-base font-semibold text-slate-100">{children}</h2>
          ),
          h3: ({ children }) => (
            <h3 className="pt-1.5 text-sm font-semibold text-slate-200">{children}</h3>
          ),
          p: ({ children }) => <p className="whitespace-pre-wrap break-words">{children}</p>,
          ul: ({ children }) => <ul className="list-disc space-y-1 pl-5">{children}</ul>,
          ol: ({ children }) => <ol className="list-decimal space-y-1 pl-5">{children}</ol>,
          blockquote: ({ children }) => (
            <blockquote className="border-l-2 border-sky-400/50 pl-3 italic text-slate-400">
              {children}
            </blockquote>
          ),
          table: ({ children }) => <CopyableTable>{children}</CopyableTable>,
          th: ({ children }) => (
            <th className="border-b border-[#262c36] bg-[#161b22] px-3 py-2 font-semibold text-slate-200">
              {children}
            </th>
          ),
          td: ({ children }) => (
            <td className="border-b border-[#262c36]/60 px-3 py-1.5 text-slate-300">{children}</td>
          ),
          a: ({ href, children }) => {
            const wsRef = href ? parseWorkspacePathRef(href) : null;
            return (
              <a
                href={href}
                onClick={(e) => {
                  // Prevent Tauri WebView from navigating away from bundled UI
                  e.preventDefault();
                  if (wsRef) {
                    useFilePreviewStore.getState().openWorkspaceFile(wsRef.relPath, wsRef.line);
                    return;
                  }
                  if (href) void navigator.clipboard.writeText(href);
                }}
                title={
                  wsRef
                    ? `Open ${wsRef.relPath}${wsRef.line ? `:${wsRef.line}` : ''} in Files panel`
                    : href
                      ? `${href} (click to copy)`
                      : undefined
                }
                className="text-sky-400 underline decoration-sky-400/40 hover:text-sky-300"
              >
                {children}
              </a>
            );
          },
          code: ({ className: codeClass, children }) => {
            const match = /language-([\w-]+)/.exec(codeClass ?? '');
            const lang = match?.[1]?.toLowerCase();
            const text = extractNodeText(children).replace(/\n$/, '');
            if (lang === 'mermaid') {
              return <MermaidBlock code={text} isStreaming={isStreaming} />;
            }
            if (!codeClass && !text.includes('\n')) {
              const wsRef = parseWorkspacePathRef(text);
              if (wsRef) {
                return (
                  <button
                    type="button"
                    onClick={() => useFilePreviewStore.getState().openWorkspaceFile(wsRef.relPath, wsRef.line)}
                    title={`Open ${wsRef.relPath}${wsRef.line ? `:${wsRef.line}` : ''} in Files panel`}
                    className="inline rounded-md bg-[#161b22] px-1.5 py-0.5 font-mono text-[12px] text-sky-300 underline decoration-sky-400/35 underline-offset-2 transition hover:bg-[#1e2633] hover:text-sky-200 hover:decoration-sky-300"
                  >
                    {children}
                  </button>
                );
              }
              return (
                <code className="rounded-md bg-[#161b22] px-1.5 py-0.5 font-mono text-[12px] text-sky-300">
                  {children}
                </code>
              );
            }
            return (
              <CodeBlock language={lang} rawText={text}>
                <code className={codeClass}>{children}</code>
              </CodeBlock>
            );
          },
          pre: ({ children }) => <>{children}</>,
        }}
      >
        {content}
      </ReactMarkdown>
    </div>
  );
});
