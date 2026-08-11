import React from 'react';
import { Monitor, FolderUp, Shield, Activity, Power, Command } from 'lucide-react';
import { TelemetryData } from '../types';

interface ToolbarProps {
  activeMonitor: number;
  onSwitchMonitor: (monitorId: number) => void;
  onTriggerCtrlAltDel: () => void;
  onToggleFileDrawer: () => void;
  onTogglePermissionsDrawer: () => void;
  onDisconnect: () => void;
  telemetry: TelemetryData;
  isFileDrawerOpen: boolean;
  isPermissionsDrawerOpen: boolean;
}

export const Toolbar: React.FC<ToolbarProps> = ({
  activeMonitor,
  onSwitchMonitor,
  onTriggerCtrlAltDel,
  onToggleFileDrawer,
  onTogglePermissionsDrawer,
  onDisconnect,
  telemetry,
  isFileDrawerOpen,
  isPermissionsDrawerOpen,
}) => {
  return (
    <div className="floating-toolbar">
      {/* Monitor Switcher */}
      <div style={{ display: 'flex', alignItems: 'center', gap: '0.25rem' }}>
        <button
          className={`btn-secondary ${activeMonitor === 1 ? 'active' : ''}`}
          onClick={() => onSwitchMonitor(1)}
          style={{
            fontSize: '0.8rem',
            padding: '0.35rem 0.75rem',
            background: activeMonitor === 1 ? 'var(--accent-primary)' : undefined,
            color: activeMonitor === 1 ? '#fff' : undefined,
          }}
        >
          <Monitor size={14} />
          Monitor 1
        </button>
        <button
          className={`btn-secondary ${activeMonitor === 2 ? 'active' : ''}`}
          onClick={() => onSwitchMonitor(2)}
          style={{
            fontSize: '0.8rem',
            padding: '0.35rem 0.75rem',
            background: activeMonitor === 2 ? 'var(--accent-primary)' : undefined,
            color: activeMonitor === 2 ? '#fff' : undefined,
          }}
        >
          <Monitor size={14} />
          Monitor 2
        </button>
      </div>

      <div className="toolbar-divider" />

      {/* Ctrl+Alt+Del Trigger */}
      <button
        className="btn-secondary"
        onClick={onTriggerCtrlAltDel}
        title="Send Ctrl+Alt+Del macro to remote host"
        style={{ fontSize: '0.8rem', padding: '0.35rem 0.75rem' }}
      >
        <Command size={14} />
        Ctrl+Alt+Del
      </button>

      {/* File Drawer Toggle */}
      <button
        className="btn-secondary"
        onClick={onToggleFileDrawer}
        title="File Transfer Drawer"
        style={{
          fontSize: '0.8rem',
          padding: '0.35rem 0.75rem',
          borderColor: isFileDrawerOpen ? 'var(--accent-secondary)' : undefined,
          background: isFileDrawerOpen ? 'rgba(6, 182, 212, 0.2)' : undefined,
        }}
      >
        <FolderUp size={14} style={{ color: 'var(--accent-secondary)' }} />
        Files
      </button>

      {/* Permissions Toggle */}
      <button
        className="btn-secondary"
        onClick={onTogglePermissionsDrawer}
        title="Host Permissions Settings"
        style={{
          fontSize: '0.8rem',
          padding: '0.35rem 0.75rem',
          borderColor: isPermissionsDrawerOpen ? 'var(--accent-primary)' : undefined,
          background: isPermissionsDrawerOpen ? 'rgba(99, 102, 241, 0.2)' : undefined,
        }}
      >
        <Shield size={14} style={{ color: 'var(--accent-primary)' }} />
        Permissions
      </button>

      <div className="toolbar-divider" />

      {/* Latency RTT & FPS Telemetry Pill */}
      <div className="pill-telemetry">
        <div className="telemetry-item">
          <Activity size={13} style={{ color: telemetry.rttMs < 30 ? 'var(--accent-success)' : 'var(--accent-warning)' }} />
          <span>RTT: {telemetry.rttMs} ms</span>
        </div>
        <span style={{ opacity: 0.3 }}>|</span>
        <div className="telemetry-item">
          <span>{telemetry.fps} FPS</span>
        </div>
      </div>

      <div className="toolbar-divider" />

      {/* Disconnect Button */}
      <button
        className="btn-primary"
        onClick={onDisconnect}
        style={{
          background: 'linear-gradient(135deg, #ef4444, #dc2626)',
          boxShadow: '0 0 15px rgba(239, 68, 68, 0.4)',
          fontSize: '0.8rem',
          padding: '0.35rem 0.85rem',
        }}
      >
        <Power size={14} />
        Disconnect
      </button>
    </div>
  );
};
