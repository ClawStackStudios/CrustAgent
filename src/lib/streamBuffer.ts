export interface BufferedDeltas {
  conversationId: string;
  turnId: string;
  lastSeq: number;
  text: string;
  reasoning: string;
  toolOutput: Record<string, string>;
}

/**
 * requestAnimationFrame delta accumulator keeping React at 60fps during rapid SSE streaming.
 * Coalesces deltas outside React and flushes once per animation frame (or immediately before control events).
 */
export class StreamDeltaBuffer {
  private pending = new Map<string, BufferedDeltas>();
  private rafId: number | null = null;
  private onFlush: (batch: BufferedDeltas[]) => void;

  constructor(onFlush: (batch: BufferedDeltas[]) => void) {
    this.onFlush = onFlush;
  }

  pushText(conversationId: string, turnId: string, seq: number, delta: string) {
    const entry = this.getOrCreate(conversationId, turnId, seq);
    entry.text += delta;
    entry.lastSeq = Math.max(entry.lastSeq, seq);
    this.schedule();
  }

  pushReasoning(conversationId: string, turnId: string, seq: number, delta: string) {
    const entry = this.getOrCreate(conversationId, turnId, seq);
    entry.reasoning += delta;
    entry.lastSeq = Math.max(entry.lastSeq, seq);
    this.schedule();
  }

  pushToolOutput(
    conversationId: string,
    turnId: string,
    seq: number,
    toolRunId: string,
    chunk: string,
  ) {
    const entry = this.getOrCreate(conversationId, turnId, seq);
    entry.toolOutput[toolRunId] = (entry.toolOutput[toolRunId] ?? '') + chunk;
    entry.lastSeq = Math.max(entry.lastSeq, seq);
    this.schedule();
  }

  flushNow() {
    if (this.rafId !== null) {
      cancelAnimationFrame(this.rafId);
      this.rafId = null;
    }
    if (this.pending.size === 0) return;
    const batch = Array.from(this.pending.values());
    this.pending.clear();
    this.onFlush(batch);
  }

  private getOrCreate(conversationId: string, turnId: string, seq: number): BufferedDeltas {
    let entry = this.pending.get(conversationId);
    if (!entry || entry.turnId !== turnId) {
      entry = {
        conversationId,
        turnId,
        lastSeq: seq,
        text: '',
        reasoning: '',
        toolOutput: {},
      };
      this.pending.set(conversationId, entry);
    }
    return entry;
  }

  private schedule() {
    if (this.rafId !== null) return;
    this.rafId = requestAnimationFrame(() => {
      this.rafId = null;
      this.flushNow();
    });
  }
}
