// TerminalTab Component — xterm.js Terminal Instance
// Renders an interactive SSH terminal connected to a Tauri backend session

import { useEffect, useRef, useCallback } from 'react';
import { Terminal } from '@xterm/xterm';
import { FitAddon } from '@xterm/addon-fit';
import { WebLinksAddon } from '@xterm/addon-web-links';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { useAppStore, SshTab } from '../stores/appStore';
import '@xterm/xterm/css/xterm.css';
import './TerminalTab.css';

interface Props {
  tab: SshTab;
}

export default function TerminalTab({ tab }: Props) {
  const termRef = useRef<HTMLDivElement>(null);
  const xtermRef = useRef<Terminal | null>(null);
  const fitAddonRef = useRef<FitAddon | null>(null);
  const { updateTab } = useAppStore();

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
      if (tab.sessionId) {
        try {
          await invoke('ssh_send_data', {
            sessionId: tab.sessionId,
            data,
          });
        } catch (e) {
          console.error('Failed to send data:', e);
        }
      }
    });

    // Handle window resize
    const handleResize = () => {
      fitAddon.fit();
      if (tab.sessionId) {
        invoke('ssh_resize', {
          sessionId: tab.sessionId,
          cols: term.cols,
          rows: term.rows,
        }).catch(console.error);
      }
    };
    window.addEventListener('resize', handleResize);

    // Connect to SSH if not yet
    if (!tab.sessionId && tab.host) {
      term.writeln(`\x1b[33m⏳ Connecting to ${tab.host.username}@${tab.host.ip}:${tab.host.port}...\x1b[0m`);

      try {
        const result = await invoke<{
          session_id: string;
          success: boolean;
          error: string | null;
        }>('ssh_connect', {
          request: {
            host: tab.host.ip,
            port: tab.host.port,
            username: tab.host.username,
            auth_type: tab.host.auth_type,
            password: tab.host.password_encrypted,
            key_path: tab.host.private_key_encrypted,
          },
        });

        if (result.success) {
          updateTab(tab.id, {
            sessionId: result.session_id,
            isConnected: true,
            isConnecting: false,
          });
          term.writeln(`\x1b[32m✅ Connected!\x1b[0m\r\n`);
        } else {
          updateTab(tab.id, { isConnecting: false });
          term.writeln(`\x1b[31m❌ Connection failed: ${result.error}\x1b[0m`);
        }
      } catch (e) {
        updateTab(tab.id, { isConnecting: false });
        term.writeln(`\x1b[31m❌ Error: ${e}\x1b[0m`);
      }
    }

    // Listen for SSH output events from Tauri
    const unlisten = await listen<{ session_id: string; data: number[] }>(
      'ssh-output',
      (event) => {
        if (event.payload.session_id === tab.sessionId) {
          const bytes = new Uint8Array(event.payload.data);
          term.write(bytes);
        }
      }
    );

    return () => {
      unlisten();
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
      {tab.isConnecting && (
        <div className="terminal-overlay">
          <div className="connecting-spinner">⏳</div>
          <div>Connecting...</div>
        </div>
      )}
    </div>
  );
}
