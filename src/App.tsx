import { useEffect, useRef, useState } from 'react';
import { ipc, subscribeEvents } from './lib/ipc';
import { AutomationsView } from './components/automations/AutomationsView';
import { CenterPane } from './components/chat/CenterPane';
import { RightPanel } from './components/panel/RightPanel';
import { SettingsModal } from './components/settings/SettingsModal';
import { LeftSidebar } from './components/sidebar/LeftSidebar';
import { LeftIconRail } from './components/sidebar/LeftSidebarRail';
import { ProjectSettingsModal } from './components/sidebar/ProjectSettingsModal';
import { useAutomationsStore } from './state/useAutomationsStore';
import { useBrainPanelStore } from './state/useBrainPanelStore';
import { useChatStreamStore } from './state/useChatStreamStore';
import { useSettingsStore } from './state/useSettingsStore';
import { useWorkbenchStore } from './state/useWorkbenchStore';

export function App() {
  const {
    activeWorkspaceId,
    activeConversationId,
    leftSidebarOpen,
    rightPanelOpen,
    leftWidth,
    rightWidth,
    hydrateWorkspaces,
    refreshConversations,
    createNewChat,
    toggleLeftSidebar,
    setRightPanelOpen,
    setLeftWidth,
    setRightWidth,
  } = useWorkbenchStore();

  const hydrateSettings = useSettingsStore((s) => s.hydrate);
  const openSettings = useSettingsStore((s) => s.openModal);
  const defaultModelId = useSettingsStore((s) => s.settings.default_model_id);
  const hydrateConversation = useChatStreamStore((s) => s.hydrateConversation);
  const handleEvent = useChatStreamStore((s) => s.handleEvent);
  const { loadArtifacts, loadBrain, setActiveTab, setCurrentConversation, panelSide, panelExpanded } =
    useBrainPanelStore();
  const automationsOpen = useAutomationsStore((s) => s.viewOpen);

  const dragRef = useRef<'left' | 'panel' | null>(null);
  const peekTimerRef = useRef<number | null>(null);
  const [filterOpen, setFilterOpen] = useState(false);
  const [peekOpen, setPeekOpen] = useState(false);

  const clearPeekTimer = () => {
    if (peekTimerRef.current !== null) {
      window.clearTimeout(peekTimerRef.current);
      peekTimerRef.current = null;
    }
  };
  const startPeek = () => {
    if (useWorkbenchStore.getState().leftSidebarOpen) return;
    clearPeekTimer();
    peekTimerRef.current = window.setTimeout(() => setPeekOpen(true), 300);
  };
  const endPeek = () => {
    clearPeekTimer();
    peekTimerRef.current = window.setTimeout(() => setPeekOpen(false), 120);
  };
  useEffect(() => clearPeekTimer, []);
  useEffect(() => {
    if (leftSidebarOpen) setPeekOpen(false);
  }, [leftSidebarOpen]);

  // Boot: bind Tauri v2 event channel + hydrate settings & workspaces
  useEffect(() => {
    void hydrateSettings();
    void hydrateWorkspaces();

    void subscribeEvents((ev) => {
      const wb = useWorkbenchStore.getState();
      handleEvent(
        ev,
        (convId) => {
          const isCurrent = convId === wb.activeConversationId;
          void useBrainPanelStore.getState().loadArtifacts(convId, isCurrent);
          if (isCurrent) {
            setActiveTab('artifacts');
            wb.setRightPanelOpen(true);
          }
        },
        (wsId) => {
          if (wsId === wb.activeWorkspaceId) {
            void useBrainPanelStore.getState().loadBrain(wsId);
          }
        },
        () => {
          void useWorkbenchStore.getState().refreshConversations();
        },
      );
    });
  }, [hydrateSettings, hydrateWorkspaces, handleEvent, setActiveTab]);

  // Rehydrate Brain Inspector & custom nudges on workspace change
  useEffect(() => {
    if (!activeWorkspaceId) return;
    void loadBrain(activeWorkspaceId);
    void useSettingsStore.getState().loadNudges(activeWorkspaceId);
  }, [activeWorkspaceId, loadBrain]);

  // Rehydrate conversation detail & artifacts on chat selection
  useEffect(() => {
    setCurrentConversation(activeConversationId);
    if (activeConversationId) {
      useAutomationsStore.getState().setViewOpen(false);
    }
    if (!activeConversationId) return;
    void hydrateConversation(activeConversationId);
    void loadArtifacts(activeConversationId, false);
  }, [activeConversationId, hydrateConversation, loadArtifacts, setCurrentConversation]);

  // Global keyboard shortcuts (Ctrl+B, Ctrl+\, Ctrl+,, Ctrl+N, Ctrl+.)
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      const mod = e.ctrlKey || e.metaKey;
      if (!mod) return;
      if (e.key === 'b' || e.key === 'B') {
        e.preventDefault();
        toggleLeftSidebar();
      } else if (e.key === '\\') {
        e.preventDefault();
        setRightPanelOpen(!useWorkbenchStore.getState().rightPanelOpen);
      } else if (e.key === ',') {
        e.preventDefault();
        openSettings();
      } else if (e.key === 'n' || e.key === 'N') {
        e.preventDefault();
        void createNewChat(defaultModelId);
      } else if (e.key === '.') {
        const cid = useWorkbenchStore.getState().activeConversationId;
        if (cid) {
          e.preventDefault();
          void ipc.cancelTurn(cid);
        }
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [toggleLeftSidebar, setRightPanelOpen, openSettings, createNewChat, defaultModelId, refreshConversations]);

  // Resizable 4px pointer-capture gutters (supports both left & right panelSide)
  useEffect(() => {
    const onMove = (e: PointerEvent) => {
      if (dragRef.current === 'left') {
        setLeftWidth(e.clientX - 52);
      } else if (dragRef.current === 'panel') {
        const side = useBrainPanelStore.getState().panelSide;
        if (side === 'right') {
          setRightWidth(window.innerWidth - e.clientX);
        } else {
          const wb = useWorkbenchStore.getState();
          const leftOffset = 52 + (wb.leftSidebarOpen ? wb.leftWidth + 4 : 0);
          setRightWidth(e.clientX - leftOffset);
        }
      }
    };
    const onUp = () => {
      dragRef.current = null;
      document.body.style.cursor = '';
    };
    window.addEventListener('pointermove', onMove);
    window.addEventListener('pointerup', onUp);
    return () => {
      window.removeEventListener('pointermove', onMove);
      window.removeEventListener('pointerup', onUp);
    };
  }, [setLeftWidth, setRightWidth]);

  const panelGutter = (
    <div
      onPointerDown={() => {
        dragRef.current = 'panel';
        document.body.style.cursor = 'col-resize';
      }}
      className="w-1 shrink-0 cursor-col-resize bg-transparent transition hover:bg-sky-400/40"
    />
  );

  const panelSlot = rightPanelOpen ? (
    <>
      {panelSide === 'right' && !panelExpanded && panelGutter}
      <div
        style={{ width: panelExpanded ? 'min(80vw, 920px)' : `min(${rightWidth}px, 80vw)` }}
        className="h-full shrink-0"
      >
        <RightPanel />
      </div>
      {panelSide === 'left' && !panelExpanded && panelGutter}
    </>
  ) : null;

  return (
    <div className="relative flex h-screen w-screen overflow-hidden bg-[#0d1117] text-slate-100">
      <LeftIconRail
        panelOpen={leftSidebarOpen}
        filterOpen={filterOpen}
        onTogglePanel={toggleLeftSidebar}
        onOpenChats={() => {
          useAutomationsStore.getState().setViewOpen(false);
          if (!leftSidebarOpen) toggleLeftSidebar();
        }}
        onToggleFilter={() => {
          useAutomationsStore.getState().setViewOpen(false);
          if (!leftSidebarOpen) {
            toggleLeftSidebar();
            setFilterOpen(true);
            return;
          }
          setFilterOpen((v) => !v);
        }}
        onPeekStart={startPeek}
        onPeekEnd={endPeek}
      />

      {leftSidebarOpen && (
        <>
          <div style={{ width: leftWidth }} className="h-full shrink-0">
            <LeftSidebar filterOpen={filterOpen} onToggleFilter={setFilterOpen} />
          </div>
          <div
            onPointerDown={() => {
              dragRef.current = 'left';
              document.body.style.cursor = 'col-resize';
            }}
            className="w-1 shrink-0 cursor-col-resize bg-transparent transition hover:bg-sky-400/40"
          />
        </>
      )}

      {!leftSidebarOpen && peekOpen && (
        <div
          onPointerEnter={clearPeekTimer}
          onPointerLeave={endPeek}
          style={{ width: leftWidth }}
          className="fixed bottom-2 left-[52px] top-2 z-40"
        >
          <LeftSidebar filterOpen={filterOpen} onToggleFilter={setFilterOpen} isPeek />
        </div>
      )}

      {panelSide === 'left' && panelSlot}
      {automationsOpen ? (
        <div className="min-w-0 flex-1 overflow-hidden">
          <AutomationsView />
        </div>
      ) : (
        <CenterPane />
      )}
      {panelSide === 'right' && panelSlot}

      <SettingsModal />
      <ProjectSettingsModal />
    </div>
  );
}
export default App;
