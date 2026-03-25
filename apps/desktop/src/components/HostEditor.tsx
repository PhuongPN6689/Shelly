// HostEditor Component — Add/Edit Host Modal
// Form for creating or editing SSH host entries

import { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { useAppStore, Host } from '../stores/appStore';
import './HostEditor.css';

export default function HostEditor() {
  const { showHostEditor, editingHost, setShowHostEditor, addHost, updateHost } =
    useAppStore();

  const [name, setName] = useState('');
  const [ip, setIp] = useState('');
  const [port, setPort] = useState(22);
  const [username, setUsername] = useState('root');
  const [authType, setAuthType] = useState('password');
  const [password, setPassword] = useState('');
  const [keyPath, setKeyPath] = useState('');
  const [vaultRef, setVaultRef] = useState('');
  const [tags, setTags] = useState('');
  const [notes, setNotes] = useState('');
  const [isSaving, setIsSaving] = useState(false);
  const [error, setError] = useState('');

  useEffect(() => {
    if (editingHost) {
      setName(editingHost.name);
      setIp(editingHost.ip);
      setPort(editingHost.port);
      setUsername(editingHost.username);
      setAuthType(editingHost.auth_type);
      setPassword(editingHost.password_encrypted || '');
      setKeyPath(editingHost.private_key_encrypted || '');
      setVaultRef(editingHost.vault_ref || '');
      const parsedTags: string[] = JSON.parse(editingHost.tags || '[]');
      setTags(parsedTags.join(', '));
      setNotes(editingHost.notes || '');
    } else {
      resetForm();
    }
  }, [editingHost]);

  function resetForm() {
    setName('');
    setIp('');
    setPort(22);
    setUsername('root');
    setAuthType('password');
    setPassword('');
    setKeyPath('');
    setVaultRef('');
    setTags('');
    setNotes('');
    setError('');
  }

  async function handleSubmit(e: React.FormEvent) {
    e.preventDefault();
    setError('');
    setIsSaving(true);

    const tagList = tags
      .split(',')
      .map((t) => t.trim())
      .filter(Boolean);

    try {
      if (editingHost) {
        const result = await invoke<Host>('update_host', {
          id: editingHost.id,
          name,
          ip,
          port,
          username,
          authType,
          password: authType === 'password' ? password : null,
          privateKey: authType === 'key' ? keyPath : null,
          vaultRef: authType === 'vault' ? vaultRef : null,
          tags: tagList,
          notes,
        });
        updateHost(result);
      } else {
        const result = await invoke<Host>('create_host', {
          name,
          ip,
          port,
          username,
          authType,
          password: authType === 'password' ? password : null,
          privateKey: authType === 'key' ? keyPath : null,
          vaultRef: authType === 'vault' ? vaultRef : null,
          tags: tagList,
          notes,
        });
        addHost(result);
      }
      setShowHostEditor(false);
      resetForm();
    } catch (e: any) {
      setError(e?.toString() || 'Failed to save host');
    } finally {
      setIsSaving(false);
    }
  }

  if (!showHostEditor) return null;

  return (
    <div className="modal-overlay" onClick={() => setShowHostEditor(false)}>
      <div className="modal-content" onClick={(e) => e.stopPropagation()}>
        <div className="modal-header">
          <h3>{editingHost ? 'Edit Host' : 'New Host'}</h3>
          <button
            className="btn-close"
            onClick={() => setShowHostEditor(false)}
          >
            ×
          </button>
        </div>

        <form onSubmit={handleSubmit} className="host-form">
          {error && <div className="form-error">{error}</div>}

          <div className="form-row">
            <div className="form-group">
              <label>Name</label>
              <input
                type="text"
                value={name}
                onChange={(e) => setName(e.target.value)}
                placeholder="My Server"
                required
              />
            </div>
            <div className="form-group">
              <label>Tags</label>
              <input
                type="text"
                value={tags}
                onChange={(e) => setTags(e.target.value)}
                placeholder="production, web"
              />
            </div>
          </div>

          <div className="form-row">
            <div className="form-group flex-2">
              <label>Host / IP</label>
              <input
                type="text"
                value={ip}
                onChange={(e) => setIp(e.target.value)}
                placeholder="192.168.1.100"
                required
              />
            </div>
            <div className="form-group flex-1">
              <label>Port</label>
              <input
                type="number"
                value={port}
                onChange={(e) => setPort(parseInt(e.target.value))}
                min={1}
                max={65535}
              />
            </div>
          </div>

          <div className="form-row">
            <div className="form-group">
              <label>Username</label>
              <input
                type="text"
                value={username}
                onChange={(e) => setUsername(e.target.value)}
                placeholder="root"
                required
              />
            </div>
            <div className="form-group">
              <label>Auth Method</label>
              <select
                value={authType}
                onChange={(e) => setAuthType(e.target.value)}
              >
                <option value="password">Password</option>
                <option value="key">Private Key</option>
                <option value="vault">Vault (Bitwarden/1Password)</option>
              </select>
            </div>
          </div>

          {authType === 'password' && (
            <div className="form-group">
              <label>Password</label>
              <input
                type="password"
                value={password}
                onChange={(e) => setPassword(e.target.value)}
                placeholder="••••••••"
              />
            </div>
          )}
          {authType === 'key' && (
            <div className="form-group">
              <label>Private Key Path</label>
              <input
                type="text"
                value={keyPath}
                onChange={(e) => setKeyPath(e.target.value)}
                placeholder="~/.ssh/id_rsa"
              />
            </div>
          )}
          {authType === 'vault' && (
            <div className="form-group">
              <label>Vault Reference (ID)</label>
              <div className="vault-input">
                <select 
                  onChange={(e) => {
                    const prefix = e.target.value;
                    const value = vaultRef.includes(':') ? vaultRef.split(':')[1] : vaultRef;
                    setVaultRef(`${prefix}:${value}`);
                  }}
                  value={vaultRef.startsWith('1pw') ? '1pw' : 'bw'}
                >
                  <option value="bw">Bitwarden</option>
                  <option value="1pw">1Password</option>
                </select>
                <input
                  type="text"
                  value={vaultRef.includes(':') ? vaultRef.split(':')[1] : vaultRef}
                  onChange={(e) => {
                    const prefix = vaultRef.startsWith('1pw') ? '1pw' : 'bw';
                    setVaultRef(`${prefix}:${e.target.value}`);
                  }}
                  placeholder="Item ID"
                />
              </div>
              <p className="form-hint">Reference format: prefix:ID (e.g., bw:uuid)</p>
            </div>
          )}

          <div className="form-group">
            <label>Notes</label>
            <textarea
              value={notes}
              onChange={(e) => setNotes(e.target.value)}
              placeholder="Optional notes about this server..."
              rows={2}
            />
          </div>

          <div className="form-actions">
            <button
              type="button"
              className="btn-cancel"
              onClick={() => setShowHostEditor(false)}
            >
              Cancel
            </button>
            <button type="submit" className="btn-save" disabled={isSaving}>
              {isSaving ? 'Saving...' : editingHost ? 'Update' : 'Add Host'}
            </button>
          </div>
        </form>
      </div>
    </div>
  );
}
