import { HostPermissions, TelemetryData } from '../types';

export interface WebRTCClientEvents {
  onStatusChange: (status: 'disconnected' | 'registering' | 'connecting' | 'connected' | 'error', error?: string) => void;
  onRegistered: (peerId: string, passcode: string) => void;
  onRemoteStream: (stream: MediaStream) => void;
  onTelemetryUpdate: (telemetry: TelemetryData) => void;
  onPermissionsUpdate: (permissions: HostPermissions) => void;
  onFileChunk: (chunk: any) => void;
}

export class WebRTCClient {
  private ws: WebSocket | null = null;
  private pc: RTCPeerConnection | null = null;
  private dataChannel: RTCDataChannel | null = null;
  private peerId: string = '';
  private targetPeerId: string = '';
  private isHost: boolean = false;

  private pingInterval: number | null = null;
  private lastPingTime: number = 0;
  private frameCounter: number = 0;
  private fpsInterval: number | null = null;

  constructor(
    private signalingUrl: string = 'wss://light-cups-run.loca.lt',
    private events: WebRTCClientEvents
  ) {}

  public connectSignaling(isHost: boolean = false) {
    this.isHost = isHost;
    this.events.onStatusChange('registering');

    try {
      this.ws = new WebSocket(this.signalingUrl);

      this.ws.onopen = () => {
        this.ws?.send(JSON.stringify({
          type: 'register_peer',
          isHost
        }));
      };

      this.ws.onmessage = (event) => {
        this.handleSignalingMessage(JSON.parse(event.data));
      };

      this.ws.onerror = (err) => {
        console.error('[Signaling Error]', err);
        this.events.onStatusChange('error', 'Signaling server connection failed');
      };

      this.ws.onclose = () => {
        this.events.onStatusChange('disconnected');
      };
    } catch (e: any) {
      this.events.onStatusChange('error', e.message || 'Failed to connect');
    }
  }

  public connectToPeer(targetPeerId: string, passcode: string) {
    this.targetPeerId = targetPeerId;
    this.events.onStatusChange('connecting');

    if (this.ws && this.ws.readyState === WebSocket.OPEN) {
      this.ws.send(JSON.stringify({
        type: 'connect_request',
        targetPeerId,
        passcode
      }));
    } else {
      this.events.onStatusChange('error', 'Signaling server disconnected');
    }
  }

  private handleSignalingMessage(msg: any) {
    switch (msg.type) {
      case 'registered':
        this.peerId = msg.peerId;
        this.events.onRegistered(msg.peerId, msg.passcode);
        this.events.onStatusChange('disconnected');
        break;

      case 'connect_response':
        if (!msg.success) {
          this.events.onStatusChange('error', msg.error || 'Connection rejected');
        } else {
          this.initPeerConnection();
          this.createOffer();
        }
        break;

      case 'incoming_connection':
        this.targetPeerId = msg.fromPeerId;
        this.initPeerConnection();
        break;

      case 'sdp_offer':
        this.handleOffer(msg.sdp, msg.fromPeerId);
        break;

      case 'sdp_answer':
        this.handleAnswer(msg.sdp);
        break;

      case 'ice_candidate':
        if (msg.candidate && this.pc) {
          this.pc.addIceCandidate(new RTCIceCandidate(msg.candidate)).catch(console.error);
        }
        break;

      case 'peer_disconnected':
        this.disconnect();
        this.events.onStatusChange('disconnected');
        break;

      case 'permissions_update':
        if (msg.permissions) {
          this.events.onPermissionsUpdate(msg.permissions);
        }
        break;
    }
  }

  private initPeerConnection() {
    const config: RTCConfiguration = {
      iceServers: [
        { urls: 'stun:stun.l.google.com:19302' },
        { urls: 'stun:stun1.l.google.com:19302' }
      ]
    };

    this.pc = new RTCPeerConnection(config);

    this.pc.onicecandidate = (event) => {
      if (event.candidate && this.ws) {
        this.ws.send(JSON.stringify({
          type: 'ice_candidate',
          targetPeerId: this.targetPeerId,
          candidate: event.candidate
        }));
      }
    };

    this.pc.ontrack = (event) => {
      if (event.streams && event.streams[0]) {
        this.events.onRemoteStream(event.streams[0]);
      }
    };

    this.pc.onconnectionstatechange = () => {
      const state = this.pc?.connectionState;
      if (state === 'connected') {
        this.events.onStatusChange('connected');
        this.startTelemetryPing();
      } else if (state === 'failed' || state === 'disconnected' || state === 'closed') {
        this.events.onStatusChange('disconnected');
        this.stopTelemetryPing();
      }
    };

    if (!this.isHost) {
      // Controller creates DataChannel
      this.dataChannel = this.pc.createDataChannel('control', { ordered: true });
      this.setupDataChannel(this.dataChannel);
    } else {
      // Host receives DataChannel
      this.pc.ondatachannel = (event) => {
        this.dataChannel = event.channel;
        this.setupDataChannel(this.dataChannel);
      };
    }
  }

  private async createOffer() {
    if (!this.pc) return;
    try {
      const offer = await this.pc.createOffer();
      await this.pc.setLocalDescription(offer);

      this.ws?.send(JSON.stringify({
        type: 'sdp_offer',
        targetPeerId: this.targetPeerId,
        sdp: offer
      }));
    } catch (e) {
      console.error('[WebRTC Offer Error]', e);
    }
  }

  private async handleOffer(sdp: RTCSessionDescriptionInit, fromPeerId: string) {
    if (!this.pc) this.initPeerConnection();
    try {
      await this.pc!.setRemoteDescription(new RTCSessionDescription(sdp));
      const answer = await this.pc!.createAnswer();
      await this.pc!.setLocalDescription(answer);

      this.ws?.send(JSON.stringify({
        type: 'sdp_answer',
        targetPeerId: fromPeerId,
        sdp: answer
      }));
    } catch (e) {
      console.error('[WebRTC Answer Error]', e);
    }
  }

  private async handleAnswer(sdp: RTCSessionDescriptionInit) {
    if (!this.pc) return;
    try {
      await this.pc.setRemoteDescription(new RTCSessionDescription(sdp));
    } catch (e) {
      console.error('[WebRTC Remote Description Error]', e);
    }
  }

  private setupDataChannel(channel: RTCDataChannel) {
    channel.onopen = () => {
      console.log('[RTCDataChannel] Opened successfully');
    };

    channel.onmessage = (event) => {
      try {
        const payload = JSON.parse(event.data);
        if (payload.type === 'pong') {
          const rtt = Math.max(1, Date.now() - payload.timestamp_ms);
          this.events.onTelemetryUpdate({
            rttMs: rtt,
            fps: 60,
            packetsLost: 0,
            bitrateKbps: 4500
          });
        } else if (payload.type === 'ping') {
          this.sendControlMessage({ type: 'pong', timestamp_ms: payload.timestamp_ms });
        } else if (payload.type === 'permissions_update') {
          this.events.onPermissionsUpdate(payload.permissions);
        } else if (payload.type === 'file_chunk') {
          this.events.onFileChunk(payload);
        }
      } catch (e) {
        console.error('[DataChannel message parse error]', e);
      }
    };
  }

  public sendControlMessage(payload: any) {
    if (this.dataChannel && this.dataChannel.readyState === 'open') {
      this.dataChannel.send(JSON.stringify(payload));
    }
  }

  public sendMouseMove(normX: number, normY: number) {
    this.sendControlMessage({ type: 'mouse_move', norm_x: normX, norm_y: normY });
  }

  public sendMouseButton(button: 'left' | 'right' | 'middle', down: boolean, normX: number, normY: number) {
    this.sendControlMessage({ type: 'mouse_button', button, down, norm_x: normX, norm_y: normY });
  }

  public sendMouseScroll(deltaX: number, deltaY: number) {
    this.sendControlMessage({ type: 'mouse_scroll', delta_x: deltaX, delta_y: deltaY });
  }

  public sendKeyEvent(hidCode: number, down: boolean) {
    this.sendControlMessage({ type: 'key_event', hid_code: hidCode, down });
  }

  public sendPermissionsUpdate(permissions: HostPermissions) {
    this.sendControlMessage({ type: 'permissions_update', permissions });
    if (this.ws && this.ws.readyState === WebSocket.OPEN) {
      this.ws.send(JSON.stringify({
        type: 'permissions_update',
        targetPeerId: this.targetPeerId,
        permissions
      }));
    }
  }

  private startTelemetryPing() {
    this.pingInterval = window.setInterval(() => {
      this.lastPingTime = Date.now();
      this.sendControlMessage({ type: 'ping', timestamp_ms: this.lastPingTime });
    }, 1000);
  }

  private stopTelemetryPing() {
    if (this.pingInterval) {
      clearInterval(this.pingInterval);
      this.pingInterval = null;
    }
  }

  public disconnect() {
    this.stopTelemetryPing();
    if (this.dataChannel) {
      this.dataChannel.close();
      this.dataChannel = null;
    }
    if (this.pc) {
      this.pc.close();
      this.pc = null;
    }
    if (this.ws) {
      this.ws.close();
      this.ws = null;
    }
    this.events.onStatusChange('disconnected');
  }
}
