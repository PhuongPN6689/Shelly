import React from 'react';

interface HostData {
  name: String;
  ip: String;
  port: number;
  username: String;
}

interface ConflictResolverProps {
  local: HostData;
  remote: HostData;
  onResolve: (resolved: HostData) => void;
}

const ConflictResolver: React.FC<ConflictResolverProps> = ({ local, remote, onResolve }) => {
  return (
    <div className="conflict-resolver">
      <h2>Sync Conflict Detected</h2>
      <p>A version mismatch was found for this host. Please choose which version to keep or merge manually.</p>
      
      <div className="diff-view">
        <div className="side local">
          <h3>Local Version</h3>
          <pre>{JSON.stringify(local, null, 2)}</pre>
          <button onClick={() => onResolve(local)}>Keep Local</button>
        </div>
        
        <div className="side remote">
          <h3>Remote Version</h3>
          <pre>{JSON.stringify(remote, null, 2)}</pre>
          <button onClick={() => onResolve(remote)}>Keep Remote</button>
        </div>
      </div>

      <style jsx>{`
        .conflict-resolver {
          padding: 20px;
          background: #1e1e1e;
          color: #eee;
          border-radius: 8px;
        }
        .diff-view {
          display: flex;
          gap: 20px;
          margin-top: 20px;
        }
        .side {
          flex: 1;
          padding: 10px;
          border: 1px solid #444;
          border-radius: 4px;
        }
        pre {
          background: #252525;
          padding: 10px;
          overflow: auto;
        }
        button {
          margin-top: 10px;
          width: 100%;
          padding: 8px;
          cursor: pointer;
        }
      `}</style>
    </div>
  );
};

export default ConflictResolver;
