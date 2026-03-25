// Shelly SSH Client — Main App Layout
// Three-panel layout: Sidebar | Main (TabBar + Terminal) | RightPanel

import { useAppStore } from './stores/appStore';
import Sidebar from './components/Sidebar';
import TabBar from './components/TabBar';
import TerminalTab from './components/TerminalTab';
import RightPanel from './components/RightPanel';
import HostEditor from './components/HostEditor';
import ToastContainer from './components/Toast';
import { useToast } from './hooks/useToast';
import './App.css';

type NotifyFn = (type: 'success' | 'error' | 'warning' | 'info', title: string, msg?: string) => void;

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

function TerminalGrid({ onNotify }: { onNotify: NotifyFn }) {
  const { tabs, activeTabId, splitLayout } = useAppStore();

  if (tabs.length === 0) return <WelcomeScreen />;

  const [rows, cols] = splitLayout.split('x').map(Number);
  // In grid mode, we show a subset. In 1x1 mode, we technically show only the active one,
  // but we want to KEEP others mounted to avoid losing terminal state.
  
  const isGrid = splitLayout !== '1x1';

  return (
    <div
      className={isGrid ? "terminal-grid" : "terminal-stack"}
      style={isGrid ? {
        gridTemplateRows: `repeat(${rows}, 1fr)`,
        gridTemplateColumns: `repeat(${cols}, 1fr)`,
        display: 'grid',
        height: '100%',
      } : {
        position: 'relative',
        height: '100%',
        width: '100%',
      }}
    >
      {tabs.map((tab) => {
        const isVisible = isGrid || tab.id === activeTabId;
        return (
          <div
            key={tab.id}
            className={isGrid ? "grid-cell" : "stack-cell"}
            style={{
              display: isVisible ? 'block' : 'none',
              height: '100%',
              width: '100%',
              position: isGrid ? 'relative' : 'absolute',
              top: 0,
              left: 0,
            }}
          >
            <TerminalTab tab={tab} onNotify={onNotify} />
          </div>
        );
      })}
    </div>
  );
}

export default function App() {
  const { toasts, dismiss, toast } = useToast();

  const handleNotify: NotifyFn = (type, title, msg) => {
    if (type === 'success') toast.success(title, msg);
    else if (type === 'error') toast.error(title, msg);
    else if (type === 'warning') toast.warning(title, msg);
    else toast.info(title, msg);
  };

  // Check if running in Tauri environment
  // In Tauri v2, window.__TAURI_INTERNALS__ is the most reliable check for the frontend
  const isTauri = typeof window !== 'undefined' && 
    ((window as any).__TAURI_INTERNALS__ !== undefined || (window as any).__TAURI__ !== undefined);

  if (!isTauri) {
    return (
      <div className="browser-warning">
        <div className="warning-content">
          <div className="warning-icon">🐚</div>
          <h1>Oops! Shelly is a Desktop App</h1>
          <p>SSH and SFTP features require local system access provided by the <strong>Tauri</strong> runtime.</p>
          <div className="warning-steps">
            <p>Please run the following command in your terminal:</p>
            <code>npm run tauri dev</code>
            <p>If you haven't installed dependencies, run <code>npm install</code> first.</p>
          </div>
        </div>
      </div>
    );
  }

  return (
    <div className="app">
      <Sidebar />
      <div className="main-area">
        <TabBar />
        <div className="terminal-area">
          <TerminalGrid onNotify={handleNotify} />
        </div>
      </div>
      <RightPanel />
      <HostEditor />
      <ToastContainer toasts={toasts} onDismiss={dismiss} />
    </div>
  );
}
