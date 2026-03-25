import { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { useAppStore, Tunnel } from '../stores/appStore';
import './TunnelManager.css';

export default function TunnelManager() {
  const { tabs, activeTabId, tunnels, addTunnel, removeTunnel, updateTunnel } = useAppStore();
  const [localPort, setLocalPort] = useState(8080);
  const [remoteHost, setRemoteHost] = useState('127.0.0.1');
  const [remotePort, setRemotePort] = useState(80);
  const [isAdding, setIsAdding] = useState(false);

  const activeTab = tabs.find((t) => t.id === activeTabId);

  async function handleStartTunnel() {
    if (!activeTab?.sessionId) return;

    const config = {
      id: crypto.randomUUID(),
      direction: 'Local',
      local_host: '127.0.0.1',
      local_port: localPort,
      remote_host: remoteHost,
      remote_port: remotePort,
    };

    try {
      const tunnelId = await invoke<string>('ssh_start_tunnel', {
        sessionId: activeTab.sessionId,
        config,
      });

      addTunnel({
        id: tunnelId,
        session_id: activeTab.sessionId,
        local_port: localPort,
        remote_host: remoteHost,
        remote_port: remotePort,
        is_active: true,
      });
      setIsAdding(false);
    } catch (e) {
      console.error('Failed to start tunnel:', e);
      alert(`Failed to start tunnel: ${e}`);
    }
  }

  async function handleStopTunnel(tunnel: Tunnel) {
    try {
      await invoke('ssh_stop_tunnel', {
        sessionId: tunnel.session_id,
        tunnelId: tunnel.id,
      });
      removeTunnel(tunnel.id);
    } catch (e) {
      console.error('Failed to stop tunnel:', e);
      // Even if it fails on backend, we might want to remove it if it's dead
      removeTunnel(tunnel.id);
    }
  }

  return (
    <div className="tunnel-manager">
      <div className="tunnel-header">
        <h3>SSH Tunnels</h3>
        <button className="btn-add-tunnel" onClick={() => setIsAdding(!isAdding)}>
          {isAdding ? 'Cancel' : '+ Add Tunnel'}
        </button>
      </div>

      {isAdding && (
        <div className="tunnel-form">
          <div className="form-group">
            <label>Local Port</label>
            <input 
              type="number" 
              value={localPort} 
              onChange={(e) => setLocalPort(parseInt(e.target.value))} 
            />
          </div>
          <div className="form-arrow">➔</div>
          <div className="form-group">
            <label>Remote Host:Port</label>
            <div className="remote-inputs">
              <input 
                type="text" 
                value={remoteHost} 
                onChange={(e) => setRemoteHost(e.target.value)} 
                placeholder="127.0.0.1"
              />
              <span>:</span>
              <input 
                type="number" 
                value={remotePort} 
                onChange={(e) => setRemotePort(parseInt(e.target.value))} 
              />
            </div>
          </div>
          <button 
            className="btn-start-tunnel" 
            onClick={handleStartTunnel}
            disabled={!activeTab?.isConnected}
          >
            {activeTab?.isConnected ? 'Start Forwarding' : 'Connect SSH First'}
          </button>
        </div>
      )}

      <div className="tunnel-list">
        {tunnels.length === 0 ? (
          <div className="panel-empty">No active tunnels</div>
        ) : (
          tunnels.map((tunnel) => (
            <div key={tunnel.id} className="tunnel-item">
              <div className="tunnel-info">
                <div className="tunnel-ports">
                  <span className="local">:{tunnel.local_port}</span>
                  <span className="arrow">➔</span>
                  <span className="remote">{tunnel.remote_host}:{tunnel.remote_port}</span>
                </div>
                <div className="tunnel-meta">
                  Session: {tabs.find(t => t.sessionId === tunnel.session_id)?.title || 'Unknown'}
                </div>
              </div>
              <button className="btn-stop" onClick={() => handleStopTunnel(tunnel)}>
                Stop
              </button>
            </div>
          ))
        )}
      </div>
    </div>
  );
}
