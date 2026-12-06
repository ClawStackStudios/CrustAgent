import { memo, useState } from 'react';
import ReactMarkdown from 'react-markdown';
import remarkGfm from 'remark-gfm';
import rehypeHighlight from 'rehype-highlight';
import { Check, Copy } from 'lucide-react';
import { MermaidBlock } from './MermaidBlock';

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
    trimmed.startsWith('#')
  ) {
    return trimmed;
  }
  return '';
}

function CopyablePre({ children, rawText }: { children: React.ReactNode; rawText: string }) {
  const [copied, setCopied] = useState(false);
  return (
    <div className="group relative my-2.5 overflow-hidden rounded-lg border border-[#262c36] bg-[#0d1117]">
      <button
        type="button"
        onClick={() => {
          void navigator.clipboard.writeText(rawText);
          setCopied(true);
          window.setTimeout(() => setCopied(false), 1500);
        }}
        className="absolute right-2 top-2 rounded border border-[#262c36] bg-[#161b22] p-1 text-slate-400 opacity-0 transition hover:text-slate-100 group-hover:opacity-100"
        title="Copy code"
      >
        {copied ? <Check className="h-3.5 w-3.5 text-emerald-400" /> : <Copy className="h-3.5 w-3.5" />}
      </button>
      <pre className="overflow-x-auto p-3 font-mono text-xs leading-relaxed text-slate-200">
        {children}
      </pre>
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
            <blockquote className="border-l-2 border-sky-400/50 pl-3 text-slate-400 italic">
              {children}
            </blockquote>
          ),
          table: ({ children }) => (
            <div className="my-2 overflow-x-auto rounded-lg border border-[#262c36]">
              <table className="w-full border-collapse text-left text-xs">{children}</table>
            </div>
          ),
          th: ({ children }) => (
            <th className="border-b border-[#262c36] bg-[#161b22] px-3 py-2 font-semibold text-slate-200">
              {children}
            </th>
          ),
          td: ({ children }) => (
            <td className="border-b border-[#262c36]/60 px-3 py-1.5 text-slate-300">{children}</td>
          ),
          a: ({ href, children }) => (
            <a
              href={href}
              onClick={(e) => {
                // Prevent Tauri WebView from navigating away from bundled UI
                e.preventDefault();
                if (href) void navigator.clipboard.writeText(href);
              }}
              title={href ? `${href} (click to copy)` : undefined}
              className="text-sky-400 underline decoration-sky-400/40 hover:text-sky-300"
            >
              {children}
            </a>
          ),
          code: ({ className: codeClass, children }) => {
            const match = /language-([\w-]+)/.exec(codeClass ?? '');
            const lang = match?.[1]?.toLowerCase();
            const text = String(children).replace(/\n$/, '');
            if (lang === 'mermaid') {
              return <MermaidBlock code={text} isStreaming={isStreaming} />;
            }
            if (!codeClass && !text.includes('\n')) {
              return (
                <code className="rounded bg-[#161b22] px-1.5 py-0.5 font-mono text-[12px] text-sky-300">
                  {children}
                </code>
              );
            }
            return (
              <CopyablePre rawText={text}>
                <code className={codeClass}>{children}</code>
              </CopyablePre>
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
