// TerminalTab Component — xterm.js Terminal Instance
// Renders an interactive SSH terminal connected to a Tauri backend session

import { useEffect, useRef, useCallback, useState } from 'react';
import { Terminal } from '@xterm/xterm';
import { FitAddon } from '@xterm/addon-fit';
import { WebLinksAddon } from '@xterm/addon-web-links';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { useAppStore, SshTab } from '../stores/appStore';
import '@xterm/xterm/css/xterm.css';
import './TerminalTab.css';

type NotifyFn = (type: 'success' | 'error' | 'warning' | 'info', title: string, msg?: string) => void;

interface Props {
  tab: SshTab;
  onNotify: NotifyFn;
}

export default function TerminalTab({ tab, onNotify }: Props) {
  const termRef = useRef<HTMLDivElement>(null);
  const xtermRef = useRef<Terminal | null>(null);
  const fitAddonRef = useRef<FitAddon | null>(null);
  const { updateTab, isBroadcastMode, tabs, splitLayout, addHistory } = useAppStore();
  const commandBufferRef = useRef<string>('');
  const [connectionError, setConnectionError] = useState<string | null>(null);
  
  // Ref to store current sessionId to be used in the listener callback
  // preventing closures from being stuck with stale (null) values.
  const sessionIdRef = useRef<string | null>(tab.sessionId);
  
  useEffect(() => {
    sessionIdRef.current = tab.sessionId;
  }, [tab.sessionId]);

  const initTerminal = useCallback(async () => {
    if (!termRef.current || xtermRef.current) return;

    // Create xterm.js instance
    const term = new Terminal({
      cursorBlink: true,
      cursorStyle: 'bar',
      fontSize: 14,
      fontFamily: "'JetBrains Mono', 'Fira Code', 'Cascadia Code', Consolas, monospace",
      theme: {
        background: '#1a1b26',
        foreground: '#c0caf5',
        cursor: '#c0caf5',
        selectionBackground: '#33467c',
        black: '#15161e',
        red: '#f7768e',
        green: '#9ece6a',
        yellow: '#e0af68',
        blue: '#7aa2f7',
        magenta: '#bb9af7',
        cyan: '#7dcfff',
        white: '#a9b1d6',
        brightBlack: '#414868',
        brightRed: '#f7768e',
        brightGreen: '#9ece6a',
        brightYellow: '#e0af68',
        brightBlue: '#7aa2f7',
        brightMagenta: '#bb9af7',
        brightCyan: '#7dcfff',
        brightWhite: '#c0caf5',
      },
      allowProposedApi: true,
    });

    const fitAddon = new FitAddon();
    const webLinksAddon = new WebLinksAddon();
    term.loadAddon(fitAddon);
    term.loadAddon(webLinksAddon);

    term.open(termRef.current);
    fitAddon.fit();

    xtermRef.current = term;
    fitAddonRef.current = fitAddon;

    // Handle terminal input → send to SSH session
    term.onData(async (data) => {
      const currentSid = sessionIdRef.current;
      if (!currentSid) return;

      // Track command for history
      if (data === '\r' || data === '\n') {
        if (commandBufferRef.current.trim()) {
          addHistory({
            id: crypto.randomUUID(),
            session_id: currentSid,
            command: commandBufferRef.current.trim(),
            executed_at: new Date().toISOString(),
          });
        }
        commandBufferRef.current = '';
      } else if (data === '\x7f' || data === '\b') {
        commandBufferRef.current = commandBufferRef.current.slice(0, -1);
      } else if (data.length === 1 && data.charCodeAt(0) >= 32) {
        commandBufferRef.current += data;
      }

      try {
        if (isBroadcastMode) {
          const [rows, cols] = splitLayout.split('x').map(Number);
          const visibleTabs = tabs.slice(0, rows * cols);
          const sessionIds = visibleTabs
            .map((t) => t.sessionId)
            .filter((id): id is string => !!id);

          await invoke('ssh_broadcast_data', { sessionIds, data });
        } else {
          await invoke('ssh_send_data', { sessionId: currentSid, data });
        }
      } catch (e) {
        console.error('Failed to send data:', e);
      }
    });

    // Handle window resize
    const handleResize = () => {
      fitAddon.fit();
      const currentSid = sessionIdRef.current;
      if (currentSid) {
        invoke('ssh_resize', {
          sessionId: currentSid,
          cols: term.cols,
          rows: term.rows,
        }).catch(console.error);
      }
    };
    window.addEventListener('resize', handleResize);

    // Listen for SSH output events FROM TAURI - use tabId to identify the stream
    const unlistenPromise = listen<{ sessionId: string; tabId: string; data: number[] }>(
      'ssh-output',
      (event) => {
        if (event.payload.tabId === tab.id) {
          const bytes = new Uint8Array(event.payload.data);
          term.write(bytes);
        }
      }
    );

    // Connect to SSH if not yet
    if (!tab.sessionId && tab.host) {
      term.writeln(`\x1b[33m⏳ Connecting to ${tab.host.username}@${tab.host.ip}:${tab.host.port}...\x1b[0m`);

      try {
        onNotify('info', `⏳ Connecting...`, `${tab.host.username}@${tab.host.ip}:${tab.host.port}`);

        const result = await invoke<{
          session_id: string;
          success: boolean;
          error: string | null;
        }>('ssh_connect', {
          request: {
            host: tab.host.ip,
            port: tab.host.port,
            username: tab.host.username,
            authType: tab.host.auth_type,
            password: tab.host.password_encrypted,
            keyPath: tab.host.private_key_encrypted,
            vaultRef: tab.host.vault_ref,
            tabId: tab.id,
          },
        });

        if (result.success) {
          sessionIdRef.current = result.sessionId;
          updateTab(tab.id, {
            sessionId: result.sessionId,
            isConnected: true,
            isConnecting: false,
          });
          term.writeln(`\x1b[32m✅ Connected!\x1b[0m\r\n`);
          term.focus();
          setConnectionError(null);
          onNotify('success', '✅ Connected!', `Session to ${tab.host.name} is active`);
        } else {
          updateTab(tab.id, { isConnecting: false });
          const errMsg = result.error ?? 'Unknown error';
          term.writeln(`\x1b[31m❌ Connection failed: ${errMsg}\x1b[0m`);
          setConnectionError(errMsg);
          onNotify('error', '❌ Connection Failed', errMsg);
        }
      } catch (e) {
        updateTab(tab.id, { isConnecting: false });
        const errMsg = String(e);
        term.writeln(`\x1b[31m❌ Error: ${errMsg}\x1b[0m`);
        setConnectionError(errMsg);
        onNotify('error', '❌ SSH Error', errMsg);
      }
    }

    return () => {
      unlistenPromise.then(fn => fn());
      window.removeEventListener('resize', handleResize);
      term.dispose();
    };
  }, [tab.id]);

  useEffect(() => {
    const cleanup = initTerminal();
    return () => {
      cleanup.then((fn) => fn?.());
    };
  }, [initTerminal]);

  // Resize on container changes
  useEffect(() => {
    const observer = new ResizeObserver(() => {
      fitAddonRef.current?.fit();
    });
    if (termRef.current) {
      observer.observe(termRef.current);
    }
    return () => observer.disconnect();
  }, []);

  return (
    <div className="terminal-tab" data-session={tab.sessionId}>
      <div className="terminal-container" ref={termRef} />

      {/* Connecting overlay */}
      {tab.isConnecting && (
        <div className="terminal-overlay">
          <div className="overlay-icon spinning">🔐</div>
          <p className="overlay-title">Establishing SSH Connection...</p>
          <p className="overlay-subtitle">
            {tab.host.username}@{tab.host.ip}:{tab.host.port}
          </p>
        </div>
      )}

      {/* Error overlay */}
      {!tab.isConnecting && !tab.isConnected && connectionError && (
        <div className="terminal-overlay">
          <div className="overlay-icon">⚠️</div>
          <p className="overlay-title">Connection Failed</p>
          <p className="overlay-subtitle">
            {tab.host.username}@{tab.host.ip}:{tab.host.port}
          </p>
          <div className="overlay-error-msg">{connectionError}</div>
          <button
            className="overlay-retry-btn"
            onClick={() => {
              setConnectionError(null);
              updateTab(tab.id, { isConnecting: true, sessionId: null, isConnected: false });
              // Trigger re-init
              xtermRef.current?.dispose();
              xtermRef.current = null;
            }}
          >
            🔄 Retry
          </button>
        </div>
      )}
    </div>
  );
}
