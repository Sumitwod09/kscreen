import React, { useState } from 'react';
import { X, UploadCloud, File, CheckCircle2, AlertCircle } from 'lucide-react';
import { FileChunkPayload } from '../types';

interface FileDrawerProps {
  onClose: () => void;
  onSendFile: (file: File) => void;
  transfers: FileChunkPayload[];
}

export const FileDrawer: React.FC<FileDrawerProps> = ({ onClose, onSendFile, transfers }) => {
  const [isDragging, setIsDragging] = useState(false);

  const handleDragOver = (e: React.DragEvent) => {
    e.preventDefault();
    setIsDragging(true);
  };

  const handleDragLeave = () => {
    setIsDragging(false);
  };

  const handleDrop = (e: React.DragEvent) => {
    e.preventDefault();
    setIsDragging(false);
    if (e.dataTransfer.files && e.dataTransfer.files[0]) {
      onSendFile(e.dataTransfer.files[0]);
    }
  };

  const handleFileSelect = (e: React.ChangeEvent<HTMLInputElement>) => {
    if (e.target.files && e.target.files[0]) {
      onSendFile(e.target.files[0]);
    }
  };

  return (
    <div className="glass-card drawer-panel">
      <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}>
        <h3 style={{ fontSize: '1rem', fontWeight: 600 }}>File Transfer Drawer</h3>
        <button className="btn-icon" onClick={onClose} style={{ width: 28, height: 28 }}>
          <X size={16} />
        </button>
      </div>

      {/* Drag & Drop Zone */}
      <div
        onDragOver={handleDragOver}
        onDragLeave={handleDragLeave}
        onDrop={handleDrop}
        style={{
          border: `2px dashed ${isDragging ? 'var(--accent-secondary)' : 'var(--border-color)'}`,
          borderRadius: 'var(--radius-md)',
          padding: '1.5rem',
          textAlign: 'center',
          background: isDragging ? 'rgba(6, 182, 212, 0.1)' : 'rgba(0, 0, 0, 0.2)',
          transition: 'all 0.2s ease',
          cursor: 'pointer',
        }}
        onClick={() => document.getElementById('file-upload-input')?.click()}
      >
        <input
          id="file-upload-input"
          type="file"
          style={{ display: 'none' }}
          onChange={handleFileSelect}
        />
        <UploadCloud size={32} style={{ color: 'var(--accent-secondary)', margin: '0 auto 0.5rem auto' }} />
        <div style={{ fontSize: '0.85rem', fontWeight: 600 }}>Drop files here to send</div>
        <div style={{ fontSize: '0.75rem', color: 'var(--text-muted)', marginTop: '0.2rem' }}>
          Side-channel RTCDataChannel transfer
        </div>
      </div>

      {/* Transfers Queue */}
      <div style={{ overflowY: 'auto', flex: 1, display: 'flex', flexDirection: 'column', gap: '0.6rem' }}>
        <div style={{ fontSize: '0.75rem', fontWeight: 600, color: 'var(--text-muted)', textTransform: 'uppercase' }}>
          Transfer Queue ({transfers.length})
        </div>

        {transfers.length === 0 ? (
          <div style={{ fontSize: '0.8rem', color: 'var(--text-dim)', textAlign: 'center', padding: '1rem 0' }}>
            No active file transfers.
          </div>
        ) : (
          transfers.map((item) => (
            <div
              key={item.fileId}
              style={{
                background: 'rgba(255, 255, 255, 0.03)',
                border: '1px solid var(--border-color)',
                borderRadius: 'var(--radius-sm)',
                padding: '0.6rem 0.8rem',
              }}
            >
              <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', marginBottom: '0.3rem' }}>
                <div style={{ display: 'flex', alignItems: 'center', gap: '0.4rem', fontSize: '0.85rem', fontWeight: 500 }}>
                  <File size={14} style={{ color: 'var(--accent-secondary)' }} />
                  <span style={{ maxWidth: 180, overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                    {item.fileName}
                  </span>
                </div>
                {item.status === 'completed' && <CheckCircle2 size={14} style={{ color: 'var(--accent-success)' }} />}
                {item.status === 'failed' && <AlertCircle size={14} style={{ color: 'var(--accent-danger)' }} />}
              </div>

              {/* Progress bar */}
              <div style={{ width: '100%', height: 4, background: 'rgba(255, 255, 255, 0.1)', borderRadius: 2, overflow: 'hidden' }}>
                <div
                  style={{
                    width: `${item.progress}%`,
                    height: '100%',
                    background: item.status === 'completed' ? 'var(--accent-success)' : 'var(--accent-secondary)',
                    transition: 'width 0.2s ease',
                  }}
                />
              </div>
            </div>
          ))
        )}
      </div>
    </div>
  );
};
