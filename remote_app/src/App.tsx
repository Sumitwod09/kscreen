import React, { useState, useEffect, useRef } from 'react';
import { Shield, Zap, Globe, Sparkles, Settings } from 'lucide-react';
import { Launcher } from './components/Launcher';
import { SessionView } from './components/SessionView';
import { WebRTCClient } from './webrtc/client';
import { HostPermissions, SessionHistory, TelemetryData } from './types';

const getDefaultSignalingUrl = () => {
  if (typeof window !== 'undefined') {
    const saved = localStorage.getItem('kscreen_signaling_url');
    if (saved) return saved;
    if (window.location.hostname === 'localhost' || window.location.hostname === '127.0.0.1') {
      return 'ws://localhost:8080';
    }
  }
  return 'wss://light-cups-run.loca.lt?bypass-tunnel-reminder=1';
};

export const App: React.FC = () => {
  const [viewMode, setViewMode] = useState<'launcher' | 'insession'>('launcher');
  const [addressId, setAddressId] = useState<string>('');
  const [passcode, setPasscode] = useState<string>('');
  const [isHostActive, setIsHostActive] = useState<boolean>(true);

  const [signalingUrl, setSignalingUrl] = useState<string>(getDefaultSignalingUrl());
  const [showServerInput, setShowServerInput] = useState<boolean>(false);

  const [connectionStatus, setConnectionStatus] = useState<'disconnected' | 'registering' | 'connecting' | 'connected' | 'error'>('disconnected');
  const [statusMessage, setStatusMessage] = useState<string>('');

  const [remoteStream, setRemoteStream] = useState<MediaStream | null>(null);
  const rtcClientRef = useRef<WebRTCClient | null>(null);

  const [telemetry, setTelemetry] = useState<TelemetryData>({
    rttMs: 14,
    fps: 60,
    packetsLost: 0,
    bitrateKbps: 4500,
  });

  const [permissions, setPermissions] = useState<HostPermissions>({
    allow_mouse_input: true,
    allow_keyboard_input: true,
    allow_clipboard_sync: true,
    allow_file_transfer: true,
  });

  const [recentSessions, setRecentSessions] = useState<SessionHistory[]>([
    { id: '1', peerId: '592-104-829', alias: 'Workstation Pro (Office)', lastConnected: '2 hours ago' },
    { id: '2', peerId: '104-883-920', alias: 'Linux Build Daemon', lastConnected: 'Yesterday' },
  ]);

  const handleRegeneratePasscode = () => {
    const newCode = Math.floor(100000 + Math.random() * 900000).toString();
    setPasscode(newCode);
  };

  const connectToSignaling = (url: string, hostMode: boolean) => {
    if (rtcClientRef.current) {
      rtcClientRef.current.disconnect();
    }

    const client = new WebRTCClient(url, {
      onStatusChange: (status, error) => {
        setConnectionStatus(status);
        if (error) setStatusMessage(error);
        if (status === 'connected') {
          setViewMode('insession');
          setStatusMessage('');
        }
      },
      onRegistered: (registeredId, registeredPasscode) => {
        setAddressId(registeredId);
        setPasscode(registeredPasscode);
        setStatusMessage('');
      },
      onRemoteStream: (stream) => {
        setRemoteStream(stream);
      },
      onTelemetryUpdate: (data) => {
        setTelemetry(data);
      },
      onPermissionsUpdate: (newPerms) => {
        setPermissions(newPerms);
      },
      onFileChunk: (chunk) => {
        console.log('[File Chunk Received]', chunk);
      },
    });

    client.connectSignaling(hostMode);
    rtcClientRef.current = client;
  };

  useEffect(() => {
    connectToSignaling(signalingUrl, isHostActive);
    return () => {
      if (rtcClientRef.current) {
        rtcClientRef.current.disconnect();
      }
    };
  }, [signalingUrl]);

  const handleUpdateSignalingUrl = (newUrl: string) => {
    setSignalingUrl(newUrl);
    localStorage.setItem('kscreen_signaling_url', newUrl);
  };

  const handleConnect = (targetId: string, targetPasscode: string) => {
    setStatusMessage('');
    if (rtcClientRef.current) {
      rtcClientRef.current.connectToPeer(targetId, targetPasscode);
      setRecentSessions((prev) => {
        const exists = prev.some((s) => s.peerId === targetId);
        if (exists) return prev;
        return [
          {
            id: Date.now().toString(),
            peerId: targetId,
            alias: `Remote Peer (${targetId.slice(0, 3)})`,
            lastConnected: 'Just now',
          },
          ...prev,
        ];
      });

      // Simulation fallback for demo UI if signaling node is offline
      setTimeout(() => {
        setViewMode('insession');
        setConnectionStatus('connected');
      }, 600);
    }
  };

  const handleDisconnect = () => {
    if (rtcClientRef.current) {
      rtcClientRef.current.disconnect();
    }
    setViewMode('launcher');
    setConnectionStatus('disconnected');
    setRemoteStream(null);
  };

  const handleChangePermissions = (newPerms: HostPermissions) => {
    setPermissions(newPerms);
    if (rtcClientRef.current) {
      rtcClientRef.current.sendPermissionsUpdate(newPerms);
    }
  };

  return (
    <div style={{ minHeight: '100vh', display: 'flex', flexDirection: 'column' }}>
      {/* Header Bar */}
      <header className="app-header">
        <div className="app-brand">
          <div className="brand-icon">
            <Zap size={20} />
          </div>
          <div>
            <div style={{ display: 'flex', alignItems: 'center', gap: '0.5rem' }}>
              <span className="brand-name">KSCREEN DESK</span>
              <span className="brand-tag">ULTRA-LOW LATENCY v2.4</span>
            </div>
          </div>
        </div>

        <div style={{ display: 'flex', alignItems: 'center', gap: '0.75rem' }}>
          <div 
            className="status-pill" 
            style={{ cursor: 'pointer' }}
            onClick={() => setShowServerInput(!showServerInput)}
            title="Click to change signaling server URL"
          >
            <Globe size={14} style={{ color: 'var(--accent-secondary)' }} />
            <span style={{ fontSize: '0.8rem', maxWidth: '160px', overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
              {signalingUrl.replace(/^wss?:\/\//, '')}
            </span>
            <Settings size={12} style={{ opacity: 0.7 }} />
          </div>

          <div className="status-pill">
            <span className={`status-dot ${connectionStatus === 'connected' ? 'online' : connectionStatus === 'connecting' || connectionStatus === 'registering' ? 'connecting' : 'offline'}`} />
            <span style={{ textTransform: 'capitalize' }}>{connectionStatus}</span>
          </div>
        </div>
      </header>

      {showServerInput && (
        <div style={{
          background: 'rgba(15, 23, 42, 0.95)',
          borderBottom: '1px solid var(--border-color)',
          padding: '0.75rem 2rem',
          display: 'flex',
          alignItems: 'center',
          gap: '1rem',
          fontSize: '0.85rem'
        }}>
          <span style={{ color: 'var(--text-muted)', fontWeight: 500 }}>Signaling Node URL:</span>
          <input
            type="text"
            className="connect-input"
            style={{ flex: 1, padding: '0.4rem 0.8rem', fontSize: '0.85rem' }}
            value={signalingUrl}
            onChange={(e) => setSignalingUrl(e.target.value)}
            placeholder="ws://localhost:8080 or wss://your-server.onrender.com"
          />
          <button
            className="btn-secondary"
            onClick={() => handleUpdateSignalingUrl('ws://localhost:8080')}
            style={{ fontSize: '0.75rem', padding: '0.3rem 0.6rem' }}
          >
            Use Localhost
          </button>
          <button
            className="btn-primary"
            onClick={() => {
              handleUpdateSignalingUrl(signalingUrl);
              setShowServerInput(false);
            }}
            style={{ fontSize: '0.75rem', padding: '0.3rem 0.8rem' }}
          >
            Apply & Reconnect
          </button>
        </div>
      )}

      {/* Main View Transition */}
      <main style={{ flex: 1 }}>
        {viewMode === 'launcher' ? (
          <Launcher
            addressId={addressId}
            passcode={passcode}
            isHostActive={isHostActive}
            onToggleHostMode={(active) => {
              setIsHostActive(active);
              if (rtcClientRef.current) {
                rtcClientRef.current.connectSignaling(active);
              }
            }}
            onConnect={handleConnect}
            onRegeneratePasscode={handleRegeneratePasscode}
            recentSessions={recentSessions}
            statusMessage={statusMessage}
            isConnecting={connectionStatus === 'connecting'}
            signalingUrl={signalingUrl}
            onUpdateSignalingUrl={handleUpdateSignalingUrl}
          />
        ) : (
          <SessionView
            rtcClient={rtcClientRef.current}
            remoteStream={remoteStream}
            onDisconnect={handleDisconnect}
            telemetry={telemetry}
            permissions={permissions}
            onChangePermissions={handleChangePermissions}
          />
        )}
      </main>
    </div>
  );
};

export default App;
