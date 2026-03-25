// RightPanel Component — Command History + Quick Scripts
// Right sidebar showing command history and saved scripts

import { useAppStore } from '../stores/appStore';
import TunnelManager from './TunnelManager';
import './RightPanel.css';

export default function RightPanel() {
  const {
    rightPanelTab,
    setRightPanelTab,
    history,
    scripts,
    tabs,
    activeTabId,
  } = useAppStore();

  function handleRunScript(content: string) {
    // Send script content to active terminal
    const activeTab = tabs.find((t) => t.id === activeTabId);
    if (activeTab?.sessionId) {
      import('@tauri-apps/api/core').then(({ invoke }) => {
        invoke('ssh_send_data', {
          sessionId: activeTab.sessionId,
          data: content + '\n',
        }).catch(console.error);
      });
    }
  }

  function handleRerunCommand(command: string) {
    handleRunScript(command);
  }

  return (
    <aside className="right-panel">
      <div className="right-panel-tabs">
        <button
          className={`tab-btn ${rightPanelTab === 'history' ? 'active' : ''}`}
          onClick={() => setRightPanelTab('history')}
        >
          📜 History
        </button>
        <button
          className={`tab-btn ${rightPanelTab === 'scripts' ? 'active' : ''}`}
          onClick={() => setRightPanelTab('scripts')}
        >
          ⚡ Scripts
        </button>
        <button
          className={`tab-btn ${rightPanelTab === 'tunnels' ? 'active' : ''}`}
          onClick={() => setRightPanelTab('tunnels')}
        >
          🔀 Tunnels
        </button>
      </div>

      <div className="right-panel-content">
        {rightPanelTab === 'history' ? (
          <div className="history-list">
            {history.length === 0 ? (
              <div className="panel-empty">No commands yet</div>
            ) : (
              history.map((entry) => (
                <div
                  key={entry.id}
                  className="history-item"
                  onClick={() => handleRerunCommand(entry.command)}
                  title="Click to re-run"
                >
                  <code className="history-command">{entry.command}</code>
                  <span className="history-time">
                    {new Date(entry.executed_at).toLocaleTimeString()}
                  </span>
                </div>
              ))
            )}
          </div>
        ) : rightPanelTab === 'scripts' ? (
          <div className="scripts-list">
            {scripts.length === 0 ? (
              <div className="panel-empty">No scripts saved yet</div>
            ) : (
              scripts.map((script) => (
                <div key={script.id} className="script-item">
                  <div className="script-header">
                    <span className="script-name">{script.name}</span>
                    <button
                      className="btn-run"
                      onClick={() => handleRunScript(script.content)}
                      title="Run script"
                    >
                      ▶
                    </button>
                  </div>
                  {script.description && (
                    <div className="script-desc">{script.description}</div>
                  )}
                  <code className="script-content">{script.content}</code>
                </div>
              ))
            )}
          </div>
        ) : (
          <TunnelManager />
        )}
      </div>
    </aside>
  );
}
