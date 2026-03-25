// TabBar Component — SSH Session Tab Management
// Horizontal tab bar for switching between SSH sessions

import { invoke } from '@tauri-apps/api/core';
import { useAppStore } from '../stores/appStore';
import './TabBar.css';

export default function TabBar() {
  const {
    tabs,
    activeTabId,
    setActiveTab,
    removeTab,
    splitLayout,
    setSplitLayout,
    isBroadcastMode,
    toggleBroadcast,
  } = useAppStore();

  async function handleCloseTab(tabId: string) {
    const tab = tabs.find((t) => t.id === tabId);
    if (tab?.sessionId) {
      try {
        await invoke('ssh_disconnect', { sessionId: tab.sessionId });
      } catch (e) {
        console.error('Failed to disconnect:', e);
      }
    }
    removeTab(tabId);
  }

  return (
    <div className="tab-bar">
      <div className="tab-list">
        {tabs.map((tab) => (
          <div
            key={tab.id}
            className={`tab ${tab.id === activeTabId ? 'active' : ''} ${
              tab.isConnected ? 'connected' : ''
            } ${tab.isConnecting ? 'connecting' : ''}`}
            onClick={() => setActiveTab(tab.id)}
          >
            <span className="tab-status">
              {tab.isConnecting ? '🔄' : tab.isConnected ? '🟢' : '🔴'}
            </span>
            <span className="tab-title">{tab.title}</span>
            <button
              className="tab-close"
              onClick={(e) => {
                e.stopPropagation();
                handleCloseTab(tab.id);
              }}
              title="Close"
            >
              ×
            </button>
          </div>
        ))}
      </div>

      <div className="tab-bar-actions">
        {/* Broadcast toggle */}
        <button
          className={`action-btn ${isBroadcastMode ? 'broadcast-active' : ''}`}
          onClick={toggleBroadcast}
          title={isBroadcastMode ? 'Disable Broadcast' : 'Enable Broadcast'}
        >
          📡 {isBroadcastMode ? 'ON' : 'OFF'}
        </button>

        {/* Split layout selector */}
        <select
          className="layout-select"
          value={splitLayout}
          onChange={(e) => setSplitLayout(e.target.value as any)}
          title="Split Layout"
        >
          <option value="1x1">⬜ 1×1</option>
          <option value="1x2">◫ 1×2</option>
          <option value="2x1">⬒ 2×1</option>
          <option value="2x2">⊞ 2×2</option>
          <option value="2x3">2×3</option>
          <option value="3x2">3×2</option>
          <option value="3x3">3×3</option>
          <option value="4x4">4×4</option>
        </select>
      </div>
    </div>
  );
}
