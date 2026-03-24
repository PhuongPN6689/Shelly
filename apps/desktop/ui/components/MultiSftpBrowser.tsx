import React, { useState } from 'react';

interface FileItem {
  name: string;
  size: number;
  isDir: boolean;
}

const SftpBrowser: React.FC<{ serverName: string; files: FileItem[] }> = ({ serverName, files }) => {
  return (
    <div className="sftp-pane">
      <h3>{serverName}</h3>
      <ul>
        {files.map(f => (
          <li key={f.name}>
            {f.isDir ? '📁' : '📄'} {f.name} ({f.size} bytes)
            {!f.isDir && <button>Copy to Other</button>}
          </li>
        ))}
      </ul>
      <style jsx>{`
        .sftp-pane {
          flex: 1;
          border: 1px solid #333;
          padding: 10px;
          background: #111;
        }
        ul { list-style: none; padding: 0; }
        li { padding: 4px; border-bottom: 1px solid #222; display: flex; justify-content: space-between; }
      `}</style>
    </div>
  );
};

const MultiSftpBrowser: React.FC = () => {
  return (
    <div className="multi-sftp">
      <SftpBrowser serverName="Server A" files={[{ name: 'data.zip', size: 1024, isDir: false }]} />
      <SftpBrowser serverName="Server B" files={[{ name: 'logs/', size: 0, isDir: true }]} />
      <style jsx>{`
        .multi-sftp { display: flex; gap: 10px; height: 100%; }
      `}</style>
    </div>
  );
};

export default MultiSftpBrowser;
