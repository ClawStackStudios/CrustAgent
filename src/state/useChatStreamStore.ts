import { create } from 'zustand';
import { dispatchPtyOutput, usePtyStore } from './usePtyStore';
import { useQuestionsStore } from './useQuestionsStore';
import { useStepsStore } from './useStepsStore';
import { useTerminalTasksStore } from './useTerminalTasksStore';
import { formatIpcError, ipc } from '../lib/ipc';
import { StreamDeltaBuffer, type BufferedDeltas } from '../lib/streamBuffer';
import { useBrainPanelStore } from './useBrainPanelStore';
import type {
  CompactionCheckpointRecord,
  ConversationDetail,
  GateDecision,
  HarnessEvent,
  IpcError,
  MessageRecord,
  PendingGateSnapshot,
  ToolRunRecord,
} from '../lib/types';

const MAX_TERMINAL_OUTPUT_CHARS = 128 * 1024;

export interface LiveToolCard {
  toolRunId: string;
  toolName: string;
  toolSummary: string;
  toolAction: string;
  argsPreview: string;
  outputStream: string;
  resultJson: string | null;
  status: string;
  durationMs: number | null;
  seq?: number;
  kind?: 'tool' | 'nudge';
}

export interface LiveTurnState {
  turnId: string;
  modelId: string;
  lastSeq: number;
  reasoning: string;
  text: string;
  tools: LiveToolCard[];
}

export interface UsageState {
  totalTokens: number;
  contextLimit: number;
  isEstimate: boolean;
}

export interface DreamProgressState {
  model_id: string;
  steps: import('./useStepsStore').StepItem[];
  chars_received: number;
  running: boolean;
}

interface ChatStreamState {
  detailsByConv: Record<string, ConversationDetail>;
  liveTurnsByConv: Record<string, LiveTurnState>;
  terminalOutputByToolRun: Record<string, string>;
  pendingGatesByConv: Record<string, PendingGateSnapshot[]>;
  usageByConv: Record<string, UsageState>;
  compactingByConv: Record<string, string | null>;
  errorByConv: Record<string, IpcError | null>;
  dreamProgress: DreamProgressState | null;
  selectionSeq: number;

  hydrateConversation: (convId: string) => Promise<void>;
  appendOptimisticUserMessage: (convId: string, content: string) => string | null;
  removeOptimisticMessage: (convId: string, tempId: string) => void;
  applyBufferedDeltas: (batch: BufferedDeltas[]) => void;
  handleEvent: (ev: HarnessEvent, onArtifact: (convId: string) => void, onBrain: (wsId: string) => void, onRefreshConvs: () => void) => void;
  clearError: (convId: string) => void;
  updateConversationRecord: (conv: ConversationDetail['conversation']) => void;
  resolveGate: (convId: string, gateId: string, decision: GateDecision) => Promise<void>;
}

let deltaBuffer: StreamDeltaBuffer | null = null;

export function getDeltaBuffer(): StreamDeltaBuffer {
  if (!deltaBuffer) {
    deltaBuffer = new StreamDeltaBuffer((batch) => {
      useChatStreamStore.getState().applyBufferedDeltas(batch);
    });
  }
  return deltaBuffer;
}

export const useChatStreamStore = create<ChatStreamState>((set, get) => ({
  detailsByConv: {},
  liveTurnsByConv: {},
  terminalOutputByToolRun: {},
  pendingGatesByConv: {},
  usageByConv: {},
  compactingByConv: {},
  errorByConv: {},
  dreamProgress: null,
  selectionSeq: 0,

  hydrateConversation: async (convId) => {
    const reqId = get().selectionSeq + 1;
    set({ selectionSeq: reqId });
    try {
      const detail = await ipc.getConversationDetail(convId);
      if (get().selectionSeq !== reqId) return;

      const lastAsst = [...detail.messages]
        .reverse()
        .find((m) => m.role === 'assistant' && m.prompt_tokens !== null);
      const totalTokens = lastAsst
        ? (lastAsst.prompt_tokens ?? 0) + (lastAsst.completion_tokens ?? 0)
        : 0;

      set((s) => {
        const nextLive = { ...s.liveTurnsByConv };
        if (detail.active_turn) {
          nextLive[convId] = {
            turnId: detail.active_turn.turn_id,
            modelId: detail.active_turn.model_id,
            lastSeq: detail.active_turn.last_seq,
            reasoning: detail.active_turn.reasoning,
            text: detail.active_turn.text,
            tools: s.liveTurnsByConv[convId]?.tools ?? [],
          };
        } else {
          delete nextLive[convId];
        }
        return {
          detailsByConv: { ...s.detailsByConv, [convId]: detail },
          liveTurnsByConv: nextLive,
          pendingGatesByConv: { ...s.pendingGatesByConv, [convId]: detail.pending_gates },
          usageByConv: {
            ...s.usageByConv,
            [convId]: {
              totalTokens,
              contextLimit: detail.context_limit,
              isEstimate: totalTokens === 0,
            },
          },
        };
      });
    } catch (e) {
      set((s) => ({
        errorByConv: {
          ...s.errorByConv,
          [convId]: { code: 'LOAD_ERROR', message: formatIpcError(e), retryable: true },
        },
      }));
    }
  },

  applyBufferedDeltas: (batch) => {
    set((s) => {
      const nextLive = { ...s.liveTurnsByConv };
      let nextTerm: Record<string, string> | null = null;
      for (const item of batch) {
        const cur = nextLive[item.conversationId];
        if (!cur || cur.turnId !== item.turnId || item.lastSeq <= cur.lastSeq) continue;
        for (const [runId, chunk] of Object.entries(item.toolOutput)) {
          if (!chunk) continue;
          if (!nextTerm) nextTerm = { ...s.terminalOutputByToolRun };
          const combined = (nextTerm[runId] ?? '') + chunk;
          nextTerm[runId] =
            combined.length > MAX_TERMINAL_OUTPUT_CHARS
              ? combined.slice(-MAX_TERMINAL_OUTPUT_CHARS)
              : combined;
        }
        const nextTools = cur.tools.map((t) =>
          item.toolOutput[t.toolRunId]
            ? { ...t, outputStream: t.outputStream + item.toolOutput[t.toolRunId] }
            : t,
        );
        nextLive[item.conversationId] = {
          ...cur,
          lastSeq: item.lastSeq,
          text: cur.text + item.text,
          reasoning: cur.reasoning + item.reasoning,
          tools: nextTools,
        };
      }
      return nextTerm
        ? { liveTurnsByConv: nextLive, terminalOutputByToolRun: nextTerm }
        : { liveTurnsByConv: nextLive };
    });
  },

  handleEvent: (rawEv, onArtifact, onBrain, onRefreshConvs) => {
    type ExtendedHarnessEvent =
      | HarnessEvent
      | {
          type: 'goal_state_changed';
          conversation_id: string;
          goal_status: string;
          goal_prompt: string | null;
          goal_continuations: number;
          goal_started_at?: string | null;
        }
      | {
          type: 'plan_mode_changed';
          conversation_id: string;
          plan_mode: string;
        };

    const ev = rawEv as ExtendedHarnessEvent;
    const buf = getDeltaBuffer();
    if (ev.type === 'text_delta') {
      buf.pushText(ev.conversation_id, ev.turn_id, ev.seq, ev.delta);
      return;
    }
    if (ev.type === 'reasoning_delta') {
      buf.pushReasoning(ev.conversation_id, ev.turn_id, ev.seq, ev.delta);
      return;
    }
    if (ev.type === 'tool_call_output_delta') {
      buf.pushToolOutput(ev.conversation_id, ev.turn_id, ev.seq, ev.tool_run_id, ev.chunk);
      return;
    }

    // Flush pending deltas BEFORE applying any control event
    buf.flushNow();

    const patchConversation = (convId: string, patch: Record<string, unknown>) => {
      set((s) => {
        const detail = s.detailsByConv[convId];
        if (!detail) return s;
        return {
          detailsByConv: {
            ...s.detailsByConv,
            [convId]: {
              ...detail,
              conversation: {
                ...detail.conversation,
                ...patch,
              } as ConversationDetail['conversation'],
            },
          },
        };
      });
    };

    switch (ev.type) {
      case 'session_mode_changed':
        patchConversation(ev.conversation_id, {
          session_mode: ev.session_mode,
          session_intent: ev.session_intent,
        });
        break;

      case 'goal_state_changed':
        patchConversation(ev.conversation_id, {
          goal_status: ev.goal_status,
          goal_prompt: ev.goal_prompt,
          goal_continuations: ev.goal_continuations,
          ...(ev.goal_started_at !== undefined ? { goal_started_at: ev.goal_started_at } : {}),
        });
        break;

      case 'plan_mode_changed':
        patchConversation(ev.conversation_id, {
          plan_mode: ev.plan_mode,
        });
        break;

      case 'turn_started':
        set((s) => ({
          errorByConv: { ...s.errorByConv, [ev.conversation_id]: null },
          liveTurnsByConv: {
            ...s.liveTurnsByConv,
            [ev.conversation_id]: {
              turnId: ev.turn_id,
              modelId: ev.model_id,
              lastSeq: ev.seq,
              reasoning: '',
              text: '',
              tools: [],
            },
          },
        }));
        onRefreshConvs();
        break;

      case 'tool_call_started':
        set((s) => {
          const cur = s.liveTurnsByConv[ev.conversation_id];
          if (!cur || ev.seq <= cur.lastSeq) return s;
          return {
            liveTurnsByConv: {
              ...s.liveTurnsByConv,
              [ev.conversation_id]: {
                ...cur,
                lastSeq: ev.seq,
                tools: [
                  ...cur.tools,
                  {
                    toolRunId: ev.tool_run_id,
                    toolName: ev.tool_name,
                    toolSummary: ev.tool_summary,
                    toolAction: ev.tool_action,
                    argsPreview: ev.args_preview_json,
                    outputStream: '',
                    resultJson: null,
                    status: 'running',
                    durationMs: null,
                    seq: ev.seq,
                    kind: 'tool',
                  },
                ],
              },
            },
          };
        });
        break;

      case 'tool_call_finished':
        set((s) => {
          const cur = s.liveTurnsByConv[ev.conversation_id];
          if (!cur) return s;
          return {
            liveTurnsByConv: {
              ...s.liveTurnsByConv,
              [ev.conversation_id]: {
                ...cur,
                lastSeq: Math.max(cur.lastSeq, ev.seq),
                tools: cur.tools.map((t) =>
                  t.toolRunId === ev.tool_run_id
                    ? { ...t, status: ev.status, resultJson: ev.result_json, durationMs: ev.duration_ms }
                    : t,
                ),
              },
            },
          };
        });
        break;

      case 'gate_requested':
        set((s) => {
          const list = s.pendingGatesByConv[ev.conversation_id] ?? [];
          if (list.some((g) => g.gate_id === ev.gate_id)) return s;
          const snap: PendingGateSnapshot = {
            gate_id: ev.gate_id,
            conversation_id: ev.conversation_id,
            turn_id: ev.turn_id,
            tool_run_id: ev.tool_run_id,
            spec: {
              tool_name: ev.tool_name,
              tool_summary: ev.tool_summary,
              reason: ev.reason,
              reason_detail: ev.reason_detail,
              target_display: ev.target_display,
              suggested_prefix: ev.suggested_prefix,
              allow_prefix_option: ev.allow_prefix_option,
              suggested_site: ev.suggested_site,
              allow_site_options: ev.allow_site_options,
            },
          };
          return {
            pendingGatesByConv: {
              ...s.pendingGatesByConv,
              [ev.conversation_id]: [...list, snap],
            },
          };
        });
        onRefreshConvs();
        break;

      case 'gate_resolved':
        set((s) => ({
          pendingGatesByConv: {
            ...s.pendingGatesByConv,
            [ev.conversation_id]: (s.pendingGatesByConv[ev.conversation_id] ?? []).filter(
              (g) => g.gate_id !== ev.gate_id,
            ),
          },
        }));
        onRefreshConvs();
        break;

      case 'question_requested':
        useQuestionsStore.getState().addQuestion({
          question_id: ev.question_id,
          conversation_id: ev.conversation_id,
          turn_id: ev.turn_id,
          tool_run_id: ev.tool_run_id,
          questions: ev.questions,
        });
        break;

      case 'question_resolved':
        useQuestionsStore.getState().removeQuestion(ev.conversation_id, ev.question_id);
        break;

      case 'terminal_task_updated':
        useTerminalTasksStore.getState().upsertTask(ev.task);
        break;

      case 'terminal_task_chunk':
        useTerminalTasksStore.getState().appendChunk(ev.task_id, ev.chunk);
        break;

      case 'pty_output':
        dispatchPtyOutput(ev.pty_id, ev.data_b64);
        break;

      case 'pty_exited':
        usePtyStore.getState().markExited(ev.pty_id);
        break;

      case 'steps_updated':
        useStepsStore.getState().setSteps(ev.conversation_id, ev.steps);
        break;

      case 'nudge_injected':
        set((s) => {
          const cur = s.liveTurnsByConv[ev.conversation_id];
          if (!cur || ev.seq <= cur.lastSeq) return s;
          return {
            liveTurnsByConv: {
              ...s.liveTurnsByConv,
              [ev.conversation_id]: {
                ...cur,
                lastSeq: ev.seq,
                tools: [
                  ...cur.tools,
                  {
                    toolRunId: `nudge-${ev.turn_id}-${ev.seq}`,
                    toolName: 'nudge',
                    toolSummary: ev.summary,
                    toolAction: ev.summary,
                    argsPreview: JSON.stringify({ kind: ev.nudge_kind, names: ev.nudge_names }),
                    outputStream: '',
                    resultJson: null,
                    status: 'noted',
                    durationMs: null,
                    seq: ev.seq,
                    kind: 'nudge',
                  },
                ],
              },
            },
          };
        });
        break;

      case 'usage_updated':
        set((s) => ({
          usageByConv: {
            ...s.usageByConv,
            [ev.conversation_id]: {
              totalTokens: ev.total_tokens,
              contextLimit: ev.context_limit,
              isEstimate: ev.is_estimate,
            },
          },
        }));
        break;

      case 'compaction_started':
        set((s) => ({
          compactingByConv: { ...s.compactingByConv, [ev.conversation_id]: ev.stage },
        }));
        break;

      case 'compaction_completed':
        set((s) => ({
          compactingByConv: { ...s.compactingByConv, [ev.conversation_id]: null },
          usageByConv: {
            ...s.usageByConv,
            [ev.conversation_id]: {
              totalTokens: ev.new_token_estimate,
              contextLimit: s.usageByConv[ev.conversation_id]?.contextLimit ?? 128_000,
              isEstimate: true,
            },
          },
        }));
        void get().hydrateConversation(ev.conversation_id);
        break;

      case 'artifact_updated':
        onArtifact(ev.conversation_id);
        break;

      case 'brain_updated':
        onBrain(ev.workspace_id);
        break;

      case 'agent_edits_updated':
        void useBrainPanelStore.getState().loadAgentEdits(ev.conversation_id);
        break;

      case 'dream_progress':
        set({
          dreamProgress: {
            model_id: ev.model_id,
            steps: ev.steps,
            chars_received: ev.chars_received,
            running: ev.running,
          },
        });
        break;

      case 'turn_completed':
        set((s) => {
          const next = { ...s.liveTurnsByConv };
          delete next[ev.conversation_id];
          return { liveTurnsByConv: next };
        });
        void get().hydrateConversation(ev.conversation_id);
        onRefreshConvs();
        break;

      case 'turn_error':
        set((s) => {
          const next = { ...s.liveTurnsByConv };
          delete next[ev.conversation_id];
          return {
            liveTurnsByConv: next,
            errorByConv: { ...s.errorByConv, [ev.conversation_id]: ev.error },
          };
        });
        void get().hydrateConversation(ev.conversation_id);
        onRefreshConvs();
        break;
    }
  },

  appendOptimisticUserMessage: (convId, content) => {
    const tempId = `optimistic-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`;
    let inserted = false;
    set((s) => {
      const detail = s.detailsByConv[convId];
      if (!detail) return s;
      const lastSeq = detail.messages.length > 0 ? detail.messages[detail.messages.length - 1].seq : 0;
      const optimistic: MessageRecord = {
        id: tempId,
        conversation_id: convId,
        seq: lastSeq + 1,
        role: 'user',
        content,
        reasoning: null,
        tool_calls_json: null,
        tool_call_id: null,
        prompt_tokens: null,
        completion_tokens: null,
        status: 'complete',
        created_at: new Date().toISOString(),
      };
      inserted = true;
      return {
        detailsByConv: {
          ...s.detailsByConv,
          [convId]: { ...detail, messages: [...detail.messages, optimistic] },
        },
      };
    });
    return inserted ? tempId : null;
  },

  removeOptimisticMessage: (convId, tempId) =>
    set((s) => {
      const detail = s.detailsByConv[convId];
      if (!detail) return s;
      return {
        detailsByConv: {
          ...s.detailsByConv,
          [convId]: {
            ...detail,
            messages: detail.messages.filter((m) => m.id !== tempId),
          },
        },
      };
    }),

  clearError: (convId) =>
    set((s) => ({ errorByConv: { ...s.errorByConv, [convId]: null } })),

  resolveGate: async (convId, gateId, decision) => {
    try {
      await ipc.resolveGate(gateId, decision);
    } catch (e) {
      set((s) => ({
        errorByConv: {
          ...s.errorByConv,
          [convId]: { code: 'GATE_ERROR', message: formatIpcError(e), retryable: false },
        },
      }));
    }
  },

  updateConversationRecord: (conv) =>
    set((s) => {
      const detail = s.detailsByConv[conv.id];
      if (!detail) return s;
      return {
        detailsByConv: {
          ...s.detailsByConv,
          [conv.id]: { ...detail, conversation: conv },
        },
      };
    }),
}));

export type { MessageRecord, ToolRunRecord, CompactionCheckpointRecord };
