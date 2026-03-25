import { useState, useEffect, useRef } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { useAppStore } from '../stores/appStore';
import './SftpBrowser.css';

interface SftpFileItem {
  name: string;
  size: number;
  is_dir: boolean;
  permissions: number;
  modify_time: number;
}

export default function SftpBrowser() {
  const { tabs, activeTabId } = useAppStore();
  const [currentPath, setCurrentPath] = useState('');
  const [files, setFiles] = useState<SftpFileItem[]>([]);
  const [isLoading, setIsLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const initializedRef = useRef<string | null>(null);

  const activeTab = tabs.find((t) => t.id === activeTabId);

  // Effect 1: Handle first-time connection and home directory resolution
  useEffect(() => {
    if (activeTab?.isConnected && activeTab.sessionId) {
      if (initializedRef.current !== activeTab.sessionId) {
        const initSftp = async () => {
          try {
            const sid = activeTab.sessionId!;
            initializedRef.current = sid;
            const home = await invoke<string>('sftp_get_home', { sessionId: sid });
            console.log('SFTP Home:', home);
            setCurrentPath(home);
          } catch (e) {
            console.error('Failed to get SFTP home:', e);
            initializedRef.current = activeTab.sessionId;
            setCurrentPath('/'); // Fallback to /
          }
        };
        initSftp();
      }
    } else {
      setFiles([]);
      setError(null);
      initializedRef.current = null;
      setCurrentPath(''); // Reset to empty when disconnected
    }
  }, [activeTabId, activeTab?.isConnected, activeTab?.sessionId]);

  // Effect 2: Handle loading when path changes
  useEffect(() => {
    if (activeTab?.isConnected && activeTab.sessionId && currentPath) {
      loadDirectory(currentPath);
    }
  }, [currentPath]);

  async function loadDirectory(path: string) {
    if (!activeTab?.sessionId) return;
    setIsLoading(true);
    setError(null);
    try {
      const result = await invoke<SftpFileItem[]>('sftp_list_dir', {
        sessionId: activeTab.sessionId,
        path,
      });
      console.log('SFTP result:', result);
      
      // Sort: dirs first, then alpha
      result.sort((a, b) => {
        if (a.is_dir && !b.is_dir) return -1;
        if (!a.is_dir && b.is_dir) return 1;
        return a.name.localeCompare(b.name);
      });
      // Filter out . and .. from raw listing as we handle them ourselves
      const filtered = result.filter(f => f.name !== '.' && f.name !== '..');
      
      setFiles(filtered);
      setCurrentPath(path);
    } catch (e: any) {
      console.error('SFTP load error:', e);
      setError(e.toString());
    } finally {
      setIsLoading(false);
    }
  }

  function handleNavigate(file: SftpFileItem) {
    if (!file.is_dir) return;

    if (file.name === '.') return;
    
    let newPath = currentPath;
    if (file.name === '..') {
      const parts = currentPath.split('/').filter(Boolean);
      parts.pop();
      newPath = '/' + parts.join('/');
      if (newPath === '') newPath = '/';
    } else {
      newPath = currentPath.endsWith('/') ? `${currentPath}${file.name}` : `${currentPath}/${file.name}`;
    }
    
    setCurrentPath(newPath);
  }

  if (!activeTab || !activeTab.isConnected) {
    return (
      <div className="sftp-empty">
        <p>No active SSH connection.</p>
        <p className="hint">Connect to a host first to browse its files.</p>
      </div>
    );
  }

  return (
    <div className="sftp-browser">
      <div className="sftp-header">
        <div className="sftp-path-bar">
          <input 
            type="text" 
            value={currentPath}
            onChange={(e) => setCurrentPath(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === 'Enter') loadDirectory(currentPath);
            }}
          />
          <button onClick={() => loadDirectory(currentPath)} title="Refresh">↻</button>
        </div>
      </div>
      
      {error && <div className="sftp-error">{error}</div>}
      
      <div className="sftp-file-list">
        {isLoading ? (
          <div className="sftp-loading">Loading...</div>
        ) : (
          <table>
            <thead>
              <tr>
                <th>Name</th>
                <th>Size</th>
              </tr>
            </thead>
            <tbody>
              {/* Synthetic .. entry if not at root */}
              {currentPath !== '/' && (
                <tr 
                  onDoubleClick={() => handleNavigate({ name: '..', is_dir: true } as SftpFileItem)}
                  className="is-dir parent-dir"
                >
                  <td className="file-name">
                    <span className="file-icon">📁</span>
                    ..
                  </td>
                  <td className="file-size">--</td>
                </tr>
              )}
              
              {files.map((file, idx) => (
                <tr 
                  key={idx} 
                  onDoubleClick={() => handleNavigate(file)}
                  className={file.is_dir ? 'is-dir' : 'is-file'}
                >
                  <td className="file-name">
                    <span className="file-icon">{file.is_dir ? '📁' : '📄'}</span>
                    {file.name}
                  </td>
                  <td className="file-size">
                    {file.is_dir ? '--' : formatBytes(file.size)}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>
    </div>
  );
}

function formatBytes(bytes: number, decimals = 2) {
  if (!+bytes) return '0 Bytes';
  const k = 1024;
  const dm = decimals < 0 ? 0 : decimals;
  const sizes = ['Bytes', 'KB', 'MB', 'GB', 'TB'];
  const i = Math.floor(Math.log(bytes) / Math.log(k));
  return `${parseFloat((bytes / Math.pow(k, i)).toFixed(dm))} ${sizes[i]}`;
}
