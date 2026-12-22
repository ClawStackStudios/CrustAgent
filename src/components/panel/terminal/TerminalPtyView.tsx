import { useEffect, useRef } from 'react';
import { FitAddon } from '@xterm/addon-fit';
import { Terminal } from '@xterm/xterm';
import '@xterm/xterm/css/xterm.css';
import { ipc } from '../../../lib/ipc';
import { subscribePtyOutput, type PtySnapshot } from '../../../state/usePtyStore';

function decodeBase64(b64: string): Uint8Array {
  const binary = atob(b64);
  const bytes = new Uint8Array(binary.length);
  for (let i = 0; i < binary.length; i++) {
    bytes[i] = binary.charCodeAt(i);
  }
  return bytes;
}

interface TerminalPtyViewProps {
  pty: PtySnapshot;
}

export function TerminalPtyView({ pty }: TerminalPtyViewProps) {
  const containerRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const el = containerRef.current;
    if (!el) return;

    const term = new Terminal({
      cursorBlink: true,
      fontFamily: "'JetBrains Mono', ui-monospace, SFMono-Regular, Menlo, monospace",
      fontSize: 12,
      lineHeight: 1.35,
      scrollback: 3000,
      theme: {
        background: '#0b0f14',
        foreground: '#e2e8f0',
        cursor: '#38bdf8',
        selectionBackground: '#1e3a5f',
        black: '#0f172a',
        red: '#f87171',
        green: '#4ade80',
        yellow: '#fbbf24',
        blue: '#60a5fa',
        magenta: '#c084fc',
        cyan: '#22d3ee',
        white: '#cbd5e1',
      },
    });
    const fitAddon = new FitAddon();
    term.loadAddon(fitAddon);
    term.open(el);

    // Preserve global sidebar/panel toggle shortcuts while keeping Ctrl+C/D/etc in PTY
    term.attachCustomKeyEventHandler((ev) => {
      if ((ev.ctrlKey || ev.metaKey) && (ev.key === 'b' || ev.key === 'B' || ev.key === '\\')) {
        return false;
      }
      return true;
    });

    if (pty.replay_b64) {
      try {
        term.write(decodeBase64(pty.replay_b64));
      } catch {
        // ignore corrupted replay chunk
      }
    }

    const fitAndResize = () => {
      if (el.clientWidth < 16 || el.clientHeight < 16) return;
      try {
        fitAddon.fit();
        if (term.cols >= 10 && term.rows >= 5) {
          void ipc.ptyResize(pty.pty_id, term.cols, term.rows);
        }
      } catch {
        // container may be resizing or unmounted
      }
    };
    window.requestAnimationFrame(fitAndResize);

    const dataSub = term.onData((data) => {
      void ipc.ptyWrite(pty.pty_id, data);
    });

    const unsubOut = subscribePtyOutput(pty.pty_id, (b64) => {
      try {
        term.write(decodeBase64(b64));
      } catch {
        // ignore malformed chunk
      }
    });

    let resizeTimer: number | null = null;
    const ro = new ResizeObserver(() => {
      if (resizeTimer !== null) window.clearTimeout(resizeTimer);
      resizeTimer = window.setTimeout(fitAndResize, 50);
    });
    ro.observe(el);

    return () => {
      if (resizeTimer !== null) window.clearTimeout(resizeTimer);
      ro.disconnect();
      unsubOut();
      dataSub.dispose();
      term.dispose();
    };
    // Re-initialize only when switching active pty_id
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [pty.pty_id]);

  return (
    <div className="flex min-h-0 flex-1 flex-col bg-[#0b0f14]">
      {!pty.alive && (
        <div className="border-b border-[#262c36] bg-[#161b22] px-3 py-1 font-mono text-[10px] text-slate-400">
          Session exited — close it from the sidebar or press + to start a new shell.
        </div>
      )}
      <div ref={containerRef} className="min-h-0 flex-1 overflow-hidden p-1.5" />
    </div>
  );
}
