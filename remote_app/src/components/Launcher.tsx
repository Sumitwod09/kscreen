import React, { useState } from 'react';
import { Copy, Check, Monitor, ArrowRight, ShieldCheck, Clock, RefreshCw, Key, Wifi, Globe } from 'lucide-react';
import { SessionHistory } from '../types';

interface LauncherProps {
  addressId: string;
  passcode: string;
  isHostActive: boolean;
  onToggleHostMode: (active: boolean) => void;
  onConnect: (targetId: string, passcode: string) => void;
  onRegeneratePasscode: () => void;
  recentSessions: SessionHistory[];
  statusMessage?: string;
  isConnecting: boolean;
  signalingUrl?: string;
  onUpdateSignalingUrl?: (url: string) => void;
}

export const Launcher: React.FC<LauncherProps> = ({
  addressId,
  passcode,
  isHostActive,
  onToggleHostMode,
  onConnect,
  onRegeneratePasscode,
  recentSessions,
  statusMessage,
  isConnecting,
  signalingUrl = 'ws://localhost:8080',
  onUpdateSignalingUrl,
}) => {
  const [targetId, setTargetId] = useState('');
  const [targetPasscode, setTargetPasscode] = useState('');
  const [copiedId, setCopiedId] = useState(false);
  const [copiedPasscode, setCopiedPasscode] = useState(false);

  const handleCopyId = () => {
    if (addressId) {
      navigator.clipboard.writeText(addressId);
      setCopiedId(true);
      setTimeout(() => setCopiedId(false), 2000);
    }
  };

  const handleCopyPasscode = () => {
    if (passcode) {
      navigator.clipboard.writeText(passcode);
      setCopiedPasscode(true);
      setTimeout(() => setCopiedPasscode(false), 2000);
    }
  };

  const handleFormSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    if (targetId.trim()) {
      onConnect(targetId.trim(), targetPasscode.trim());
    }
  };

  const formatInputId = (value: string) => {
    const raw = value.replace(/\D/g, '').slice(0, 9);
    if (raw.length <= 3) return raw;
    if (raw.length <= 6) return `${raw.slice(0, 3)}-${raw.slice(3)}`;
    return `${raw.slice(0, 3)}-${raw.slice(3, 6)}-${raw.slice(6)}`;
  };

  return (
    <div className="launcher-container">
      {/* Left Column: Your Address Card */}
      <div className="glass-card" style={{ padding: '1.75rem' }}>
        <div className="card-header">
          <div className="card-title">
            <ShieldCheck style={{ color: 'var(--accent-primary)' }} size={20} />
            <span>Your Address & Credentials</span>
          </div>
          <div className="status-pill">
            <span className={`status-dot ${isHostActive ? 'online' : 'offline'}`} />
            <span>{isHostActive ? 'Host Daemon Active' : 'Host Offline'}</span>
          </div>
        </div>

        <div className="address-card-body">
          {/* Address ID */}
          <div>
            <div className="address-label">Your Address ID</div>
            <div className="address-field">
              <div className="address-value">{addressId || '--- --- ---'}</div>
              <button
                className="btn-icon"
                onClick={handleCopyId}
                title="Copy Address ID"
                disabled={!addressId}
              >
                {copiedId ? <Check size={18} style={{ color: 'var(--accent-success)' }} /> : <Copy size={18} />}
              </button>
            </div>
          </div>

          {/* Passcode */}
          <div>
            <div className="address-label">Dynamic Session Passcode</div>
            <div className="passcode-field">
              <div style={{ display: 'flex', alignItems: 'center', gap: '0.5rem' }}>
                <Key size={18} style={{ color: 'var(--accent-secondary)' }} />
                <span className="passcode-value">{passcode || '------'}</span>
              </div>
              <div style={{ display: 'flex', gap: '0.4rem' }}>
                <button
                  className="btn-icon"
                  onClick={onRegeneratePasscode}
                  title="Regenerate Passcode"
                >
                  <RefreshCw size={16} />
                </button>
                <button
                  className="btn-icon"
                  onClick={handleCopyPasscode}
                  title="Copy Passcode"
                  disabled={!passcode}
                >
                  {copiedPasscode ? <Check size={18} style={{ color: 'var(--accent-success)' }} /> : <Copy size={18} />}
                </button>
              </div>
            </div>
          </div>

          {/* Host Mode Toggle */}
          <div className="toggle-switch" style={{ marginTop: '0.5rem' }}>
            <div style={{ display: 'flex', alignItems: 'center', gap: '0.75rem' }}>
              <Wifi size={18} style={{ color: isHostActive ? 'var(--accent-success)' : 'var(--text-muted)' }} />
              <div>
                <label style={{ display: 'block', fontWeight: 600 }}>Allow Remote Connections</label>
                <span style={{ fontSize: '0.75rem', color: 'var(--text-muted)' }}>
                  Accept incoming remote desktop sessions on this PC
                </span>
              </div>
            </div>
            <input
              type="checkbox"
              className="toggle-checkbox"
              checked={isHostActive}
              onChange={(e) => onToggleHostMode(e.target.checked)}
            />
          </div>
        </div>
      </div>

      {/* Right Column: Connect Bar & Recent Sessions */}
      <div className="glass-card" style={{ padding: '1.75rem' }}>
        <div className="card-header">
          <div className="card-title">
            <Monitor style={{ color: 'var(--accent-secondary)' }} size={20} />
            <span>Control Remote Desk</span>
          </div>
        </div>

        <form onSubmit={handleFormSubmit}>
          <div className="address-label" style={{ marginBottom: '0.5rem' }}>Remote Desk ID</div>
          <div className="connect-input-group">
            <input
              type="text"
              className="connect-input"
              placeholder="e.g. 839-401-294"
              value={targetId}
              onChange={(e) => setTargetId(formatInputId(e.target.value))}
            />
            <button
              type="submit"
              className="btn-primary"
              disabled={isConnecting || !targetId.trim()}
            >
              {isConnecting ? (
                <>
                  <RefreshCw className="spin" size={18} />
                  Connecting...
                </>
              ) : (
                <>
                  Connect
                  <ArrowRight size={18} />
                </>
              )}
            </button>
          </div>

          <div style={{ marginBottom: '1.5rem' }}>
            <div className="address-label" style={{ marginBottom: '0.5rem' }}>Remote Passcode (Optional)</div>
            <input
              type="password"
              className="connect-input"
              style={{ width: '100%', fontSize: '0.95rem', padding: '0.65rem 1rem' }}
              placeholder="Enter passcode if required"
              value={targetPasscode}
              onChange={(e) => setTargetPasscode(e.target.value)}
            />
          </div>
        </form>

        {statusMessage && (
          <div style={{
            padding: '0.85rem 1rem',
            borderRadius: 'var(--radius-md)',
            background: 'rgba(239, 68, 68, 0.15)',
            border: '1px solid rgba(239, 68, 68, 0.3)',
            color: '#fca5a5',
            fontSize: '0.85rem',
            marginBottom: '1.5rem'
          }}>
            <div style={{ fontWeight: 600, marginBottom: '0.3rem' }}>{statusMessage}</div>
            {statusMessage.toLowerCase().includes('signaling') && onUpdateSignalingUrl && (
              <div style={{ marginTop: '0.5rem', display: 'flex', flexWrap: 'wrap', gap: '0.5rem' }}>
                <button
                  type="button"
                  className="btn-secondary"
                  style={{ fontSize: '0.75rem', padding: '0.25rem 0.6rem' }}
                  onClick={() => onUpdateSignalingUrl('ws://localhost:8080')}
                >
                  Switch to Localhost (ws://localhost:8080)
                </button>
                <button
                  type="button"
                  className="btn-secondary"
                  style={{ fontSize: '0.75rem', padding: '0.25rem 0.6rem' }}
                  onClick={() => onUpdateSignalingUrl('wss://light-cups-run.loca.lt?bypass-tunnel-reminder=1')}
                >
                  Switch to Localtunnel
                </button>
              </div>
            )}
          </div>
        )}

        {/* Recent Sessions List */}
        <div>
          <div className="address-label" style={{ marginBottom: '0.75rem', display: 'flex', alignItems: 'center', gap: '0.4rem' }}>
            <Clock size={14} />
            <span>Recent Sessions</span>
          </div>

          <div className="recent-sessions-list">
            {recentSessions.length === 0 ? (
              <div style={{ textAlign: 'center', padding: '2rem', color: 'var(--text-dim)', fontSize: '0.85rem' }}>
                No recent remote sessions recorded.
              </div>
            ) : (
              recentSessions.map((session) => (
                <div key={session.id} className="session-item">
                  <div className="session-info">
                    <div className="session-icon">
                      <Monitor size={18} />
                    </div>
                    <div>
                      <div className="session-name">{session.alias}</div>
                      <div className="session-id">{session.peerId}</div>
                    </div>
                  </div>
                  <button
                    className="btn-secondary"
                    onClick={() => onConnect(session.peerId, '')}
                    style={{ fontSize: '0.8rem', padding: '0.4rem 0.8rem' }}
                  >
                    Reconnect
                  </button>
                </div>
              ))
            )}
          </div>
        </div>
      </div>
    </div>
  );
};
