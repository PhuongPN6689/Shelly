// Sidebar Component — Host List + SFTP Directory Tree
// Left panel showing saved hosts and remote file browser

import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { useAppStore, Host } from '../stores/appStore';
import SftpBrowser from './SftpBrowser';
import './Sidebar.css';

export default function Sidebar() {
  const { hosts, setHosts, setShowHostEditor, addTab, sidebarTab, setSidebarTab } = useAppStore();
  const [searchQuery, setSearchQuery] = useState('');
  const [isLoading, setIsLoading] = useState(true);

  useEffect(() => {
    loadHosts();
  }, []);

  async function loadHosts() {
    try {
      const result = await invoke<Host[]>('get_hosts', {});
      setHosts(result);
    } catch (e) {
      console.error('Failed to load hosts:', e);
    } finally {
      setIsLoading(false);
    }
  }

  async function handleConnect(host: Host) {
    const tabId = crypto.randomUUID();
    addTab({
      id: tabId,
      sessionId: null,
      host,
      title: host.name || host.ip,
      isConnected: false,
      isConnecting: true,
    });
  }

  async function handleDelete(host: Host) {
    if (!confirm(`Delete host "${host.name}"?`)) return;
    try {
      await invoke('delete_host', { id: host.id });
      loadHosts();
    } catch (e) {
      console.error('Failed to delete host:', e);
    }
  }

  const filteredHosts = searchQuery
    ? hosts.filter(
        (h) =>
          h.name.toLowerCase().includes(searchQuery.toLowerCase()) ||
          h.ip.includes(searchQuery)
      )
    : hosts;

  // Group hosts by tags
  const groupedHosts = filteredHosts.reduce((acc, host) => {
    const tags: string[] = JSON.parse(host.tags || '[]');
    const group = tags.length > 0 ? tags[0] : 'Ungrouped';
    if (!acc[group]) acc[group] = [];
    acc[group].push(host);
    return acc;
  }, {} as Record<string, Host[]>);

  return (
    <aside className="sidebar">
      <div className="sidebar-tabs">
        <button 
          className={`sidebar-tab ${sidebarTab === 'hosts' ? 'active' : ''}`}
          onClick={() => setSidebarTab('hosts')}
        >
          Hosts
        </button>
        <button 
          className={`sidebar-tab ${sidebarTab === 'sftp' ? 'active' : ''}`}
          onClick={() => setSidebarTab('sftp')}
        >
          SFTP
        </button>
      </div>

      {sidebarTab === 'hosts' && (
        <>
          <div className="sidebar-header">
            <h2 className="sidebar-title">
              <span className="icon">🐚</span> Hosts
            </h2>
            <button
              className="btn-add"
              onClick={() => setShowHostEditor(true)}
              title="Add Host"
            >
              +
            </button>
          </div>

      <div className="sidebar-search">
        <input
          type="text"
          placeholder="Search hosts..."
          value={searchQuery}
          onChange={(e) => setSearchQuery(e.target.value)}
          className="search-input"
        />
      </div>

      <div className="sidebar-content">
        {isLoading ? (
          <div className="sidebar-empty">Loading...</div>
        ) : filteredHosts.length === 0 ? (
          <div className="sidebar-empty">
            {searchQuery ? 'No hosts found' : 'No hosts yet. Click + to add one.'}
          </div>
        ) : (
          Object.entries(groupedHosts).map(([group, groupHosts]) => (
            <div key={group} className="host-group">
              <div className="host-group-title">{group}</div>
              {groupHosts.map((host) => (
                <div key={host.id} className="host-item">
                  <div
                    className="host-item-main"
                    onClick={() => handleConnect(host)}
                    title={`Connect to ${host.ip}:${host.port}`}
                  >
                    <div className="host-icon">
                      {host.auth_type === 'key' ? '🔑' : '🔒'}
                    </div>
                    <div className="host-info">
                      <div className="host-name">{host.name}</div>
                      <div className="host-addr">
                        {host.username}@{host.ip}:{host.port}
                      </div>
                    </div>
                  </div>
                  <div className="host-actions">
                    <button
                      className="btn-icon"
                      onClick={() => setShowHostEditor(true, host)}
                      title="Edit"
                    >
                      ✏️
                    </button>
                    <button
                      className="btn-icon"
                      onClick={() => handleDelete(host)}
                      title="Delete"
                    >
                      🗑️
                    </button>
                  </div>
                </div>
              ))}
            </div>
          ))
        )}
      </div>
        </>
      )}

      {sidebarTab === 'sftp' && (
        <SftpBrowser />
      )}
    </aside>
  );
}
