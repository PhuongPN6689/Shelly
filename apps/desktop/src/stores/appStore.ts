// Shelly — Global State Store (Zustand)
// Manages hosts, sessions, tabs, scripts, and history state.

import { create } from 'zustand';

// Types
export interface Host {
  id: string;
  name: string;
  ip: string;
  port: number;
  username: string;
  auth_type: string;
  password_encrypted?: string;
  private_key_encrypted?: string;
  vault_ref?: string;
  tags: string;
  notes: string;
  last_connected_at?: string;
  created_at: string;
  updated_at: string;
}

export interface SshTab {
  id: string;
  sessionId: string | null;
  host: Host;
  title: string;
  isConnected: boolean;
  isConnecting: boolean;
}

export interface Script {
  id: string;
  name: string;
  content: string;
  description: string;
  is_sensitive: boolean;
  tags: string;
}

export interface HistoryEntry {
  id: string;
  host_id?: string;
  session_id?: string;
  command: string;
  executed_at: string;
}

// Split layout types
export type SplitLayout = '1x1' | '1x2' | '2x1' | '2x2' | '2x3' | '3x2' | '3x3' | '4x4';

interface AppState {
  // Hosts
  hosts: Host[];
  setHosts: (hosts: Host[]) => void;
  addHost: (host: Host) => void;
  removeHost: (id: string) => void;
  updateHost: (host: Host) => void;

  // Tabs
  tabs: SshTab[];
  activeTabId: string | null;
  setActiveTab: (id: string) => void;
  addTab: (tab: SshTab) => void;
  removeTab: (id: string) => void;
  updateTab: (id: string, update: Partial<SshTab>) => void;

  // Layout
  splitLayout: SplitLayout;
  setSplitLayout: (layout: SplitLayout) => void;
  isBroadcastMode: boolean;
  toggleBroadcast: () => void;

  // UI panels
  showHostEditor: boolean;
  editingHost: Host | null;
  setShowHostEditor: (show: boolean, host?: Host | null) => void;

  rightPanelTab: 'history' | 'scripts';
  setRightPanelTab: (tab: 'history' | 'scripts') => void;

  // Scripts
  scripts: Script[];
  setScripts: (scripts: Script[]) => void;

  // History
  history: HistoryEntry[];
  setHistory: (history: HistoryEntry[]) => void;
  addHistory: (entry: HistoryEntry) => void;
}

export const useAppStore = create<AppState>((set) => ({
  // Hosts
  hosts: [],
  setHosts: (hosts) => set({ hosts }),
  addHost: (host) => set((s) => ({ hosts: [...s.hosts, host] })),
  removeHost: (id) => set((s) => ({ hosts: s.hosts.filter((h) => h.id !== id) })),
  updateHost: (host) =>
    set((s) => ({
      hosts: s.hosts.map((h) => (h.id === host.id ? host : h)),
    })),

  // Tabs
  tabs: [],
  activeTabId: null,
  setActiveTab: (id) => set({ activeTabId: id }),
  addTab: (tab) =>
    set((s) => ({
      tabs: [...s.tabs, tab],
      activeTabId: tab.id,
    })),
  removeTab: (id) =>
    set((s) => {
      const newTabs = s.tabs.filter((t) => t.id !== id);
      const newActive =
        s.activeTabId === id
          ? newTabs.length > 0
            ? newTabs[newTabs.length - 1].id
            : null
          : s.activeTabId;
      return { tabs: newTabs, activeTabId: newActive };
    }),
  updateTab: (id, update) =>
    set((s) => ({
      tabs: s.tabs.map((t) => (t.id === id ? { ...t, ...update } : t)),
    })),

  // Layout
  splitLayout: '1x1',
  setSplitLayout: (layout) => set({ splitLayout: layout }),
  isBroadcastMode: false,
  toggleBroadcast: () => set((s) => ({ isBroadcastMode: !s.isBroadcastMode })),

  // UI
  showHostEditor: false,
  editingHost: null,
  setShowHostEditor: (show, host) =>
    set({ showHostEditor: show, editingHost: host ?? null }),

  rightPanelTab: 'history',
  setRightPanelTab: (tab) => set({ rightPanelTab: tab }),

  // Scripts
  scripts: [],
  setScripts: (scripts) => set({ scripts }),

  // History
  history: [],
  setHistory: (history) => set({ history }),
  addHistory: (entry) => set((s) => ({ history: [entry, ...s.history] })),
}));
