import { Archive, ArrowLeft, ChevronsDownUp, ChevronsUpDown, FolderPlus, Search, X } from 'lucide-react';

interface ProjectTreeHeaderProps {
  isArchivedMode: boolean;
  showFilter: boolean;
  searchQuery: string;
  allCollapsed: boolean;
  onSetViewMode: (mode: 'active' | 'archived') => void;
  onToggleFilter: () => void;
  onSearchChange: (q: string) => void;
  onAddWorkspace: () => void;
  onToggleCollapseAll: () => void;
}

export function ProjectTreeHeader({
  isArchivedMode,
  showFilter,
  searchQuery,
  allCollapsed,
  onSetViewMode,
  onToggleFilter,
  onSearchChange,
  onAddWorkspace,
  onToggleCollapseAll,
}: ProjectTreeHeaderProps) {
  return (
    <>
      <div className="flex items-center justify-between px-3 py-2">
        {isArchivedMode ? (
          <div className="flex items-center gap-1.5">
            <button
              type="button"
              onClick={() => onSetViewMode('active')}
              className="inline-flex items-center gap-1 rounded-full border border-[#262c36] bg-[#161b22] px-2 py-0.5 text-[10.5px] font-medium text-slate-300 transition hover:border-sky-400/50 hover:text-sky-200"
              title="Back to active conversations"
            >
              <ArrowLeft className="h-3 w-3" />
              <span>Active</span>
            </button>
            <span className="text-[11px] font-semibold uppercase tracking-wider text-sky-300">
              Archived
            </span>
          </div>
        ) : (
          <span className="text-[11px] font-semibold uppercase tracking-wider text-slate-500">
            Projects
          </span>
        )}
        <div className="flex items-center gap-0.5">
          <button
            type="button"
            onClick={onToggleFilter}
            className={`rounded-full p-1 transition ${
              showFilter || searchQuery
                ? 'bg-[#212835] text-sky-300'
                : 'text-slate-500 hover:bg-[#1c2330] hover:text-slate-200'
            }`}
            title="Filter conversations"
          >
            <Search className="h-3.5 w-3.5" />
          </button>
          {!isArchivedMode && (
            <>
              <button
                type="button"
                onClick={() => onSetViewMode('archived')}
                className="rounded-full p-1 text-slate-500 transition hover:bg-[#1c2330] hover:text-sky-300"
                title="View archived chats"
              >
                <Archive className="h-3.5 w-3.5" />
              </button>
              <button
                type="button"
                onClick={onAddWorkspace}
                className="rounded-full p-1 text-slate-500 transition hover:bg-[#1c2330] hover:text-sky-300"
                title="Add workspace or Git worktree"
              >
                <FolderPlus className="h-3.5 w-3.5" />
              </button>
            </>
          )}
          <button
            type="button"
            onClick={onToggleCollapseAll}
            className="rounded-full p-1 text-slate-500 transition hover:bg-[#1c2330] hover:text-slate-200"
            title={allCollapsed ? 'Expand all projects' : 'Collapse all projects'}
          >
            {allCollapsed ? (
              <ChevronsUpDown className="h-3.5 w-3.5" />
            ) : (
              <ChevronsDownUp className="h-3.5 w-3.5" />
            )}
          </button>
        </div>
      </div>

      {(showFilter || searchQuery.length > 0) && (
        <div className="px-2.5 pb-2">
          <div className="relative">
            <Search className="pointer-events-none absolute left-2.5 top-2 h-3 w-3 text-slate-500" />
            <input
              type="text"
              value={searchQuery}
              onChange={(e) => onSearchChange(e.target.value)}
              placeholder={
                isArchivedMode ? 'Filter archived chats...' : 'Filter chats across projects...'
              }
              autoFocus
              className="w-full rounded-full border border-[#262c36] bg-[#0d1117] py-1.5 pl-7 pr-7 text-xs text-slate-200 placeholder:text-slate-500 focus:border-sky-400 focus:outline-none"
            />
            {searchQuery && (
              <button
                type="button"
                onClick={() => onSearchChange('')}
                className="absolute right-2 top-1.5 rounded-full p-0.5 text-slate-500 hover:text-slate-200"
                title="Clear filter"
              >
                <X className="h-3 w-3" />
              </button>
            )}
          </div>
        </div>
      )}
    </>
  );
}
