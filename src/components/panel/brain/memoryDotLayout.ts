import type { BrainEntryRecord } from '../../../lib/types';

export type BrainRegion = 'cortex' | 'hippocampus' | 'dream';

export interface StoryChapter {
  id: string;
  title: string;
  body: string;
}

export interface MemoryDot {
  id: string;
  region: Exclude<BrainRegion, 'dream'>;
  kind: 'promoted' | 'story' | 'chapter';
  label: string;
  sublabel?: string;
  x: number;
  y: number;
  radius: number;
  isNewest: boolean;
}

export const MAX_DOTS_PER_REGION = 24;

export const CORTEX_PATH =
  'M 78 156 C 58 148, 56 116, 74 96 C 84 68, 120 46, 162 42 C 206 38, 250 50, 276 78 C 296 98, 302 128, 286 150 C 276 164, 254 170, 232 166 C 218 178, 194 188, 164 184 C 138 186, 114 184, 96 174 C 86 168, 82 162, 78 156 Z';

export const HIPPOCAMPUS_PATH =
  'M 134 156 C 126 142, 134 118, 158 110 C 184 102, 214 112, 224 134 C 232 152, 220 168, 200 170 C 188 170, 180 162, 184 152 C 188 144, 200 144, 204 150 C 210 142, 204 128, 186 124 C 166 120, 148 130, 146 146 C 145 154, 140 160, 134 156 Z';

export const CEREBELLUM_PATH =
  'M 238 170 C 254 166, 278 170, 284 184 C 288 198, 274 210, 254 208 C 240 206, 230 194, 232 180 C 233 175, 235 172, 238 170 Z';

function hashString(input: string): number {
  let h = 2166136261;
  for (let i = 0; i < input.length; i += 1) {
    h ^= input.charCodeAt(i);
    h = Math.imul(h, 16777619);
  }
  return h >>> 0;
}

function seededUnit(seed: number, salt: number): number {
  const mixed = Math.imul(seed ^ (salt * 0x9e3779b9), 0x85ebca6b) >>> 0;
  return (mixed & 0xffffff) / 0xffffff;
}

export function parseStoryChapters(markdown: string | null): StoryChapter[] {
  if (!markdown || !/^##\s+/m.test(markdown)) {
    return [];
  }

  const lines = markdown.split(/\r?\n/);
  const chapters: StoryChapter[] = [];
  let preamble: string[] = [];
  let currentTitle: string | null = null;
  let currentBody: string[] = [];

  const flush = () => {
    if (currentTitle === null) return;
    chapters.push({
      id: `chapter-${chapters.length}-${hashString(currentTitle).toString(36)}`,
      title: currentTitle,
      body: currentBody.join('\n').trim(),
    });
    currentTitle = null;
    currentBody = [];
  };

  for (const line of lines) {
    const match = /^##\s+(.+)$/.exec(line);
    if (match) {
      flush();
      currentTitle = match[1].trim();
    } else if (currentTitle !== null) {
      currentBody.push(line);
    } else {
      preamble.push(line);
    }
  }
  flush();

  const intro = preamble.join('\n').trim();
  const reversed = chapters.reverse();
  if (intro) {
    reversed.push({ id: 'chapter-intro', title: 'Session Opening', body: intro });
  }
  return reversed;
}

// Parametric placement along the outer neocortex dome band (SVG viewBox 360x260)
function cortexPoint(seed: number, index: number, total: number): { x: number; y: number } {
  const frac = total <= 1 ? 0.5 : index / (total - 1);
  const jitterAngle = (seededUnit(seed, 1) - 0.5) * 0.22;
  const angle = Math.PI * (0.14 + frac * 0.72) + jitterAngle;
  const band = 0.62 + seededUnit(seed, 2) * 0.31;
  const cx = 182;
  const cy = 152;
  const rx = 108 * band;
  const ry = 88 * band;
  return {
    x: cx - Math.cos(angle) * rx,
    y: cy - Math.sin(angle) * ry,
  };
}

// Parametric placement along the curved inner hippocampus arch (SVG viewBox 360x260)
function hippocampusPoint(seed: number, index: number, total: number): { x: number; y: number } {
  const frac = total <= 1 ? 0.5 : index / (total - 1);
  const jitter = (seededUnit(seed, 3) - 0.5) * 0.16;
  const angle = Math.PI * (0.18 + frac * 0.92) + jitter;
  const thickness = (seededUnit(seed, 4) - 0.5) * 16;
  const cx = 180;
  const cy = 156;
  const rx = 50 + thickness * 0.75;
  const ry = 31 + thickness * 0.65;
  return {
    x: cx - Math.cos(angle) * rx,
    y: cy - Math.sin(angle) * ry * 0.85,
  };
}

export function layoutCortexDots(entries: BrainEntryRecord[]): {
  dots: MemoryDot[];
  overflow: number;
} {
  const visible = entries.slice(0, MAX_DOTS_PER_REGION);
  const dots: MemoryDot[] = visible.map((entry, idx) => {
    const pos = cortexPoint(hashString(entry.id), idx, visible.length);
    return {
      id: entry.id,
      region: 'cortex',
      kind: 'promoted',
      label: entry.summary,
      sublabel: entry.status === 'verified' ? 'Verified' : 'Long-Term',
      x: pos.x,
      y: pos.y,
      radius: entry.status === 'verified' ? 4.4 : 3.7,
      isNewest: idx === 0,
    };
  });
  return { dots, overflow: Math.max(0, entries.length - MAX_DOTS_PER_REGION) };
}

export function layoutHippocampusDots(
  entries: BrainEntryRecord[],
  chapters: StoryChapter[],
): { dots: MemoryDot[]; overflow: number } {
  const raw: Array<Omit<MemoryDot, 'x' | 'y' | 'isNewest'>> = [];

  for (const chapter of chapters) {
    raw.push({
      id: chapter.id,
      region: 'hippocampus',
      kind: 'chapter',
      label: chapter.title,
      sublabel: 'Story chapter',
      radius: 4.1,
    });
  }
  for (const entry of entries) {
    raw.push({
      id: entry.id,
      region: 'hippocampus',
      kind: 'story',
      label: entry.summary,
      sublabel: entry.status === 'verified' ? 'Verified entry' : 'Story entry',
      radius: 3.6,
    });
  }

  const visible = raw.slice(0, MAX_DOTS_PER_REGION);
  const dots: MemoryDot[] = visible.map((item, idx) => {
    const pos = hippocampusPoint(hashString(item.id), idx, visible.length);
    return {
      ...item,
      x: pos.x,
      y: pos.y,
      isNewest: idx === 0,
    };
  });

  return { dots, overflow: Math.max(0, raw.length - MAX_DOTS_PER_REGION) };
}
