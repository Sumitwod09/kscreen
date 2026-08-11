import React from 'react';
import { X, MousePointer, Keyboard, Clipboard, FolderSync } from 'lucide-react';
import { HostPermissions } from '../types';

interface PermissionsDrawerProps {
  onClose: () => void;
  permissions: HostPermissions;
  onChangePermissions: (newPermissions: HostPermissions) => void;
}

export const PermissionsDrawer: React.FC<PermissionsDrawerProps> = ({
  onClose,
  permissions,
  onChangePermissions,
}) => {
  const handleToggle = (key: keyof HostPermissions) => {
    onChangePermissions({
      ...permissions,
      [key]: !permissions[key],
    });
  };

  return (
    <div className="glass-card drawer-panel">
      <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}>
        <h3 style={{ fontSize: '1rem', fontWeight: 600 }}>Host Permission Controls</h3>
        <button className="btn-icon" onClick={onClose} style={{ width: 28, height: 28 }}>
          <X size={16} />
        </button>
      </div>

      <div style={{ fontSize: '0.8rem', color: 'var(--text-muted)' }}>
        Real-time permission toggles enforced on the host daemon during this active session.
      </div>

      <div style={{ display: 'flex', flexDirection: 'column', gap: '0.75rem' }}>
        {/* Mouse Input Toggle */}
        <div className="toggle-switch">
          <div style={{ display: 'flex', alignItems: 'center', gap: '0.6rem' }}>
            <MousePointer size={18} style={{ color: permissions.allow_mouse_input ? 'var(--accent-primary)' : 'var(--text-dim)' }} />
            <div>
              <label>Mouse Input</label>
              <div style={{ fontSize: '0.7rem', color: 'var(--text-muted)' }}>Allow mouse move, click, scroll</div>
            </div>
          </div>
          <input
            type="checkbox"
            className="toggle-checkbox"
            checked={permissions.allow_mouse_input}
            onChange={() => handleToggle('allow_mouse_input')}
          />
        </div>

        {/* Keyboard Input Toggle */}
        <div className="toggle-switch">
          <div style={{ display: 'flex', alignItems: 'center', gap: '0.6rem' }}>
            <Keyboard size={18} style={{ color: permissions.allow_keyboard_input ? 'var(--accent-primary)' : 'var(--text-dim)' }} />
            <div>
              <label>Keyboard Input</label>
              <div style={{ fontSize: '0.7rem', color: 'var(--text-muted)' }}>Allow keystrokes & macros</div>
            </div>
          </div>
          <input
            type="checkbox"
            className="toggle-checkbox"
            checked={permissions.allow_keyboard_input}
            onChange={() => handleToggle('allow_keyboard_input')}
          />
        </div>

        {/* Clipboard Sync Toggle */}
        <div className="toggle-switch">
          <div style={{ display: 'flex', alignItems: 'center', gap: '0.6rem' }}>
            <Clipboard size={18} style={{ color: permissions.allow_clipboard_sync ? 'var(--accent-primary)' : 'var(--text-dim)' }} />
            <div>
              <label>Clipboard Sync</label>
              <div style={{ fontSize: '0.7rem', color: 'var(--text-muted)' }}>Synchronize text copy/paste</div>
            </div>
          </div>
          <input
            type="checkbox"
            className="toggle-checkbox"
            checked={permissions.allow_clipboard_sync}
            onChange={() => handleToggle('allow_clipboard_sync')}
          />
        </div>

        {/* File Transfer Toggle */}
        <div className="toggle-switch">
          <div style={{ display: 'flex', alignItems: 'center', gap: '0.6rem' }}>
            <FolderSync size={18} style={{ color: permissions.allow_file_transfer ? 'var(--accent-primary)' : 'var(--text-dim)' }} />
            <div>
              <label>File Transfer</label>
              <div style={{ fontSize: '0.7rem', color: 'var(--text-muted)' }}>Allow side-channel file sharing</div>
            </div>
          </div>
          <input
            type="checkbox"
            className="toggle-checkbox"
            checked={permissions.allow_file_transfer}
            onChange={() => handleToggle('allow_file_transfer')}
          />
        </div>
      </div>
    </div>
  );
};
