import { Component, useEffect, useId, useState, type ReactNode } from 'react';
import DOMPurify from 'dompurify';
import mermaid from 'mermaid';
import { AlertTriangle } from 'lucide-react';

let mermaidInitialized = false;
let renderQueue: Promise<void> = Promise.resolve();

function ensureMermaidInit() {
  if (mermaidInitialized) return;
  mermaid.initialize({
    startOnLoad: false,
    securityLevel: 'strict',
    suppressErrorRendering: true,
    theme: 'dark',
    flowchart: { htmlLabels: false },
  });
  mermaidInitialized = true;
}

class MermaidErrorBoundary extends Component<
  { fallback: ReactNode; children: ReactNode },
  { hasError: boolean }
> {
  state = { hasError: false };
  static getDerivedStateFromError() {
    return { hasError: true };
  }
  render() {
    return this.state.hasError ? this.props.fallback : this.props.children;
  }
}

interface MermaidBlockProps {
  code: string;
  isStreaming?: boolean;
}

function MermaidInner({ code, isStreaming = false }: MermaidBlockProps) {
  const rawId = useId();
  const safeId = `mermaid_${rawId.replace(/[^a-zA-Z0-9_]/g, '_')}`;
  const [svgHtml, setSvgHtml] = useState<string | null>(null);
  const [renderErr, setRenderErr] = useState<string | null>(null);

  useEffect(() => {
    if (isStreaming) return;
    let cancelled = false;
    const timer = window.setTimeout(() => {
      renderQueue = renderQueue
        .then(async () => {
          if (cancelled) return;
          ensureMermaidInit();
          const renderId = `${safeId}_${Date.now()}`;
          try {
            const { svg } = await mermaid.render(renderId, code);
            const cleanSvg = DOMPurify.sanitize(svg, {
              USE_PROFILES: { svg: true, svgFilters: true },
              FORBID_TAGS: ['foreignObject', 'script', 'iframe'],
              FORBID_ATTR: ['onload', 'onerror', 'onclick'],
            });
            if (!cancelled) {
              setSvgHtml(cleanSvg);
              setRenderErr(null);
            }
          } catch (err) {
            if (!cancelled) {
              setSvgHtml(null);
              setRenderErr(err instanceof Error ? err.message : 'Invalid Mermaid syntax');
            }
          } finally {
            document.getElementById(`d${renderId}`)?.remove();
          }
        })
        .catch(() => {});
    }, 250);

    return () => {
      cancelled = true;
      window.clearTimeout(timer);
    };
  }, [code, isStreaming, safeId]);

  if (isStreaming) {
    return (
      <pre className="overflow-x-auto rounded-lg border border-[#262c36] bg-[#0d1117] p-3 font-mono text-xs text-slate-400">
        {code}
      </pre>
    );
  }

  if (renderErr || !svgHtml) {
    return (
      <div className="rounded-lg border border-amber-500/30 bg-[#0d1117] p-3">
        {renderErr && (
          <div className="mb-2 flex items-center gap-1.5 text-xs text-amber-300">
            <AlertTriangle className="h-3.5 w-3.5" />
            <span>Diagram render fallback: {renderErr}</span>
          </div>
        )}
        <pre className="overflow-x-auto font-mono text-xs text-slate-300">{code}</pre>
      </div>
    );
  }

  return (
    <div
      className="my-3 overflow-x-auto rounded-lg border border-[#262c36] bg-[#0d1117] p-4 [&_svg]:mx-auto [&_svg]:max-w-full"
      dangerouslySetInnerHTML={{ __html: svgHtml }}
    />
  );
}

export function MermaidBlock(props: MermaidBlockProps) {
  return (
    <MermaidErrorBoundary
      fallback={
        <pre className="overflow-x-auto rounded-lg border border-[#262c36] bg-[#0d1117] p-3 font-mono text-xs text-slate-300">
          {props.code}
        </pre>
      }
    >
      <MermaidInner {...props} />
    </MermaidErrorBoundary>
  );
}
