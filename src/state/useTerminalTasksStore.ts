import { create } from 'zustand';

export type TaskOwner = 'user' | 'agent';
export type TaskStatus = 'running' | 'exited' | 'killed' | 'timed_out';

export interface TaskSnapshot {
  task_id: string;
  owner: TaskOwner;
  workspace_id: string;
  conversation_id: string | null;
  command_preview: string;
  status: TaskStatus;
  exit_code: number | null;
  is_daemon: boolean;
  started_at: string;
  finished_at: string | null;
  output_tail: string;
}

export const EMPTY_TASKS: TaskSnapshot[] = [];

interface TerminalTasksState {
  tasksById: Record<string, TaskSnapshot>;
  outputByTaskId: Record<string, string>;
  selectedTaskId: string | null;
  selectTask: (taskId: string | null) => void;
  upsertTask: (task: TaskSnapshot) => void;
  appendChunk: (taskId: string, chunk: string) => void;
  removeTask: (taskId: string) => void;
  hydrateTasks: (tasks: TaskSnapshot[]) => void;
}

const MAX_CLIENT_OUTPUT = 64 * 1024;

export const useTerminalTasksStore = create<TerminalTasksState>((set) => ({
  tasksById: {},
  outputByTaskId: {},
  selectedTaskId: null,
  selectTask: (taskId) => set({ selectedTaskId: taskId }),
  upsertTask: (task) =>
    set((s) => ({
      tasksById: { ...s.tasksById, [task.task_id]: task },
      outputByTaskId:
        s.outputByTaskId[task.task_id] !== undefined
          ? s.outputByTaskId
          : { ...s.outputByTaskId, [task.task_id]: task.output_tail },
    })),
  appendChunk: (taskId, chunk) =>
    set((s) => {
      const prev = s.outputByTaskId[taskId] ?? '';
      const combined = prev + chunk;
      const trimmed =
        combined.length > MAX_CLIENT_OUTPUT
          ? combined.slice(combined.length - MAX_CLIENT_OUTPUT)
          : combined;
      return { outputByTaskId: { ...s.outputByTaskId, [taskId]: trimmed } };
    }),
  removeTask: (taskId) =>
    set((s) => {
      const nextTasks = { ...s.tasksById };
      delete nextTasks[taskId];
      const nextOut = { ...s.outputByTaskId };
      delete nextOut[taskId];
      return { tasksById: nextTasks, outputByTaskId: nextOut };
    }),
  hydrateTasks: (tasks) =>
    set((s) => {
      const nextTasks = { ...s.tasksById };
      const nextOut = { ...s.outputByTaskId };
      for (const t of tasks) {
        nextTasks[t.task_id] = t;
        if (nextOut[t.task_id] === undefined) nextOut[t.task_id] = t.output_tail;
      }
      return { tasksById: nextTasks, outputByTaskId: nextOut };
    }),
}));
