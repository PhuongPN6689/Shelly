// Shelly SSH Client — Main App Layout
// Three-panel layout: Sidebar | Main (TabBar + Terminal) | RightPanel

import { useAppStore } from './stores/appStore';
import Sidebar from './components/Sidebar';
import TabBar from './components/TabBar';
import TerminalTab from './components/TerminalTab';
import RightPanel from './components/RightPanel';
import HostEditor from './components/HostEditor';
import './App.css';

function WelcomeScreen() {
  const { setShowHostEditor } = useAppStore();
  return (
    <div className="welcome-screen">
      <div className="welcome-content">
        <div className="welcome-logo">🐚</div>
        <h1 className="welcome-title">Shelly</h1>
        <p className="welcome-subtitle">Modern SSH Client</p>
        <div className="welcome-actions">
          <button
            className="welcome-btn primary"
            onClick={() => setShowHostEditor(true)}
          >
            + Add Host
          </button>
          <p className="welcome-hint">
            or select a host from the sidebar to connect
          </p>
        </div>
      </div>
    </div>
  );
}

function TerminalGrid() {
  const { tabs, activeTabId, splitLayout } = useAppStore();

  if (tabs.length === 0) return <WelcomeScreen />;

  // Parse layout
  const [rows, cols] = splitLayout.split('x').map(Number);
  const gridTabs = tabs.slice(0, rows * cols);

  if (splitLayout === '1x1') {
    // Single tab view
    const activeTab = tabs.find((t) => t.id === activeTabId);
    if (!activeTab) return <WelcomeScreen />;
    return <TerminalTab tab={activeTab} />;
  }

  // Grid view
  return (
    <div
      className="terminal-grid"
      style={{
        gridTemplateRows: `repeat(${rows}, 1fr)`,
        gridTemplateColumns: `repeat(${cols}, 1fr)`,
      }}
    >
      {gridTabs.map((tab) => (
        <div key={tab.id} className="grid-cell">
          <TerminalTab tab={tab} />
        </div>
      ))}
    </div>
  );
}

export default function App() {
  return (
    <div className="app">
      <Sidebar />
      <div className="main-area">
        <TabBar />
        <div className="terminal-area">
          <TerminalGrid />
        </div>
      </div>
      <RightPanel />
      <HostEditor />
    </div>
  );
}
