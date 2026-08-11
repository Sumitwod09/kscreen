export interface HostPermissions {
  allow_mouse_input: boolean;
  allow_keyboard_input: boolean;
  allow_clipboard_sync: boolean;
  allow_file_transfer: boolean;
}

export interface SessionHistory {
  id: string;
  peerId: string;
  alias: string;
  lastConnected: string;
}

export interface TelemetryData {
  rttMs: number;
  fps: number;
  packetsLost: number;
  bitrateKbps: number;
}

export interface FileChunkPayload {
  fileId: string;
  fileName: string;
  chunkIndex: number;
  totalChunks: number;
  progress: number;
  status: 'queued' | 'transferring' | 'completed' | 'failed';
}

export type ConnectionStatus = 'disconnected' | 'registering' | 'connecting' | 'connected' | 'error';
