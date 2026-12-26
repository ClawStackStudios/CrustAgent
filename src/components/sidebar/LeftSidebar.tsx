import { PanelLeftClose, Search } from 'lucide-react';
import { useWorkbenchStore } from '../../state/useWorkbenchStore';
import { ProjectTree } from './ProjectTree';

interface LeftSidebarProps {
  filterOpen: boolean;
  onToggleFilter: (open: boolean) => void;
  isPeek?: boolean;
}

export function LeftSidebar({ filterOpen, onToggleFilter, isPeek = false }: LeftSidebarProps) {
  const { toggleLeftSidebar, setSearchQuery, searchQuery } = useWorkbenchStore();

  return (
    <aside
      data-peek={isPeek ? 'true' : undefined}
      className={`flex h-full flex-col border-r border-[#262c36] bg-[#131820] select-none ${
        isPeek ? 'rounded-r-2xl shadow-[0_12px_32px_rgba(0,0,0,0.5)]' : ''
      }`}
    >
      {/* Shared 48px contextual panel header */}
      <div className="flex h-12 shrink-0 items-center justify-between border-b border-[#262c36] px-3.5">
        <span className="text-[12px] font-semibold tracking-tight text-slate-200">
          Projects &amp; Chats
        </span>
        <div className="flex items-center gap-0.5">
          <button
            type="button"
            onClick={() => {
              if (filterOpen && searchQuery) setSearchQuery('');
              onToggleFilter(!filterOpen);
            }}
            className={`rounded-md p-1.5 transition ${
              filterOpen || searchQuery
                ? 'bg-[#212835] text-sky-300'
                : 'text-slate-400 hover:bg-[#212835] hover:text-slate-100'
            }`}
            title="Filter Conversation History"
            aria-label="Filter Conversation History"
          >
            <Search className="h-3.5 w-3.5" />
          </button>
          {!isPeek && (
            <button
              type="button"
              onClick={toggleLeftSidebar}
              className="rounded-md p-1.5 text-slate-400 transition hover:bg-[#212835] hover:text-slate-100"
              title="Collapse Sidebar (Ctrl+B)"
              aria-label="Collapse Sidebar"
            >
              <PanelLeftClose className="h-3.5 w-3.5" />
            </button>
          )}
        </div>
      </div>

      {/* Nested Projects > Chats Tree */}
      <ProjectTree filterOpen={filterOpen} onToggleFilter={onToggleFilter} />
    </aside>
  );
}
