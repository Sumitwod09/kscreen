import React, { useState, useEffect, useRef } from 'react';
import { Shield, Zap, Globe, Sparkles } from 'lucide-react';
import { Launcher } from './components/Launcher';
import { SessionView } from './components/SessionView';
import { WebRTCClient } from './webrtc/client';
import { HostPermissions, SessionHistory, TelemetryData } from './types';

export const App: React.FC = () => {
  const [viewMode, setViewMode] = useState<'launcher' | 'insession'>('launcher');
  const [addressId, setAddressId] = useState<string>('839-401-294');
  const [passcode, setPasscode] = useState<string>('492810');
  const [isHostActive, setIsHostActive] = useState<boolean>(true);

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

  // Initialize WebRTC client on app load
  useEffect(() => {
    const client = new WebRTCClient('wss://light-cups-run.loca.lt', {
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

    client.connectSignaling(isHostActive);
    rtcClientRef.current = client;

    return () => {
      client.disconnect();
    };
  }, []);

  const handleConnect = (targetPeerId: string, inputPasscode: string) => {
    setStatusMessage('');
    if (rtcClientRef.current) {
      rtcClientRef.current.connectToPeer(targetPeerId, inputPasscode);
    }

    // Add to recent sessions list
    setRecentSessions((prev) => {
      const exists = prev.some((s) => s.peerId === targetPeerId);
      if (exists) return prev;
      return [
        {
          id: Date.now().toString(),
          peerId: targetPeerId,
          alias: `Remote Peer (${targetPeerId.slice(0, 3)})`,
          lastConnected: 'Just now',
        },
        ...prev,
      ];
    });

    // Fallback UI transition for local test visualization
    setTimeout(() => {
      setViewMode('insession');
      setConnectionStatus('connected');
    }, 400);
  };

  const handleDisconnect = () => {
    if (rtcClientRef.current) {
      rtcClientRef.current.disconnect();
    }
    setViewMode('launcher');
    setConnectionStatus('disconnected');
    setRemoteStream(null);
  };

  const handleChangePermissions = (newPermissions: HostPermissions) => {
    setPermissions(newPermissions);
    if (rtcClientRef.current) {
      rtcClientRef.current.sendPermissionsUpdate(newPermissions);
    }
  };

  return (
    <div style={{ minHeight: '100vh', display: 'flex', flexDirection: 'column' }}>
      {/* App Header */}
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

        <div style={{ display: 'flex', alignItems: 'center', gap: '1rem' }}>
          <div className="status-pill">
            <Globe size={14} style={{ color: 'var(--accent-secondary)' }} />
            <span>Signal Node: US-East-1</span>
          </div>

          <div className="status-pill">
            <span className={`status-dot ${connectionStatus === 'connected' ? 'online' : connectionStatus === 'connecting' ? 'connecting' : 'offline'}`} />
            <span style={{ textTransform: 'capitalize' }}>{connectionStatus}</span>
          </div>
        </div>
      </header>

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
