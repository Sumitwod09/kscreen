/**
 * Remote Desktop WebSocket Signaling Server
 * 
 * Facilitates 9-digit Peer ID registration, SDP offer/answer exchange,
 * ICE candidates, and host permission sync between Host and Controller peers.
 */

const { WebSocketServer, WebSocket } = require('ws');
const http = require('http');

const PORT = process.env.PORT || 8080;

const server = http.createServer((req, res) => {
  if (req.url === '/health') {
    res.writeHead(200, { 'Content-Type': 'application/json' });
    res.end(JSON.stringify({ status: 'ok', timestamp: new Date().toISOString() }));
    return;
  }
  res.writeHead(404);
  res.end();
});

const wss = new WebSocketServer({ server });

/**
 * Connected peers map
 * Key: 9-digit Peer ID formatted as "XXX-XXX-XXX"
 * Value: { ws, isHost, passcode, sessionPeerId }
 */
const peers = new Map();

/**
 * Generate a random 9-digit Peer ID formatted as XXX-XXX-XXX
 */
function generatePeerId() {
  let id;
  do {
    const num1 = Math.floor(100 + Math.random() * 900);
    const num2 = Math.floor(100 + Math.random() * 900);
    const num3 = Math.floor(100 + Math.random() * 900);
    id = `${num1}-${num2}-${num3}`;
  } while (peers.has(id));
  return id;
}

/**
 * Generate a 6-digit dynamic numeric passcode
 */
function generatePasscode() {
  return Math.floor(100000 + Math.random() * 900000).toString();
}

/**
 * Default Coturn / STUN server configuration for fallback traversal
 */
const ICE_SERVERS = [
  { urls: 'stun:stun.l.google.com:19302' },
  { urls: 'stun:stun1.l.google.com:19302' },
  { urls: 'stun:stun2.l.google.com:19302' },
  {
    urls: 'turn:turn.remote-desktop-app.net:3478',
    username: 'guest',
    credential: 'turn_password_secure_2026'
  }
];

wss.on('connection', (ws) => {
  let currentPeerId = null;

  ws.on('message', (message) => {
    let data;
    try {
      data = JSON.parse(message.toString());
    } catch (e) {
      ws.send(JSON.stringify({ type: 'error', message: 'Invalid JSON payload' }));
      return;
    }

    switch (data.type) {
      case 'register_peer': {
        const isHost = Boolean(data.isHost);
        const customId = data.requestedId;
        const peerId = customId && !peers.has(customId) ? customId : generatePeerId();
        const passcode = generatePasscode();

        currentPeerId = peerId;
        peers.set(peerId, {
          ws,
          isHost,
          passcode,
          sessionPeerId: null
        });

        console.log(`[Signaling] Registered ${isHost ? 'Host' : 'Controller'} Peer ID: ${peerId}`);

        ws.send(JSON.stringify({
          type: 'registered',
          peerId,
          passcode,
          iceServers: ICE_SERVERS
        }));
        break;
      }

      case 'connect_request': {
        const { targetPeerId, passcode } = data;
        const targetPeer = peers.get(targetPeerId);

        if (!targetPeer) {
          ws.send(JSON.stringify({ type: 'connect_response', success: false, error: 'Peer ID not found' }));
          return;
        }

        if (passcode && targetPeer.passcode !== passcode) {
          ws.send(JSON.stringify({ type: 'connect_response', success: false, error: 'Incorrect passcode' }));
          return;
        }

        const callerPeer = peers.get(currentPeerId);
        if (callerPeer) {
          callerPeer.sessionPeerId = targetPeerId;
        }
        targetPeer.sessionPeerId = currentPeerId;

        ws.send(JSON.stringify({ type: 'connect_response', success: true, targetPeerId }));

        // Notify target peer (host) of incoming connection attempt
        targetPeer.ws.send(JSON.stringify({
          type: 'incoming_connection',
          fromPeerId: currentPeerId
        }));
        break;
      }

      case 'sdp_offer': {
        const { targetPeerId, sdp } = data;
        const targetPeer = peers.get(targetPeerId);
        if (targetPeer && targetPeer.ws.readyState === WebSocket.OPEN) {
          targetPeer.ws.send(JSON.stringify({
            type: 'sdp_offer',
            fromPeerId: currentPeerId,
            sdp
          }));
        }
        break;
      }

      case 'sdp_answer': {
        const { targetPeerId, sdp } = data;
        const targetPeer = peers.get(targetPeerId);
        if (targetPeer && targetPeer.ws.readyState === WebSocket.OPEN) {
          targetPeer.ws.send(JSON.stringify({
            type: 'sdp_answer',
            fromPeerId: currentPeerId,
            sdp
          }));
        }
        break;
      }

      case 'ice_candidate': {
        const { targetPeerId, candidate } = data;
        const targetPeer = peers.get(targetPeerId);
        if (targetPeer && targetPeer.ws.readyState === WebSocket.OPEN) {
          targetPeer.ws.send(JSON.stringify({
            type: 'ice_candidate',
            fromPeerId: currentPeerId,
            candidate
          }));
        }
        break;
      }

      case 'permissions_update': {
        const { targetPeerId, permissions } = data;
        const targetPeer = peers.get(targetPeerId);
        if (targetPeer && targetPeer.ws.readyState === WebSocket.OPEN) {
          targetPeer.ws.send(JSON.stringify({
            type: 'permissions_update',
            fromPeerId: currentPeerId,
            permissions
          }));
        }
        break;
      }

      case 'get_ice_servers': {
        ws.send(JSON.stringify({ type: 'ice_servers', iceServers: ICE_SERVERS }));
        break;
      }

      default:
        ws.send(JSON.stringify({ type: 'error', message: `Unknown message type: ${data.type}` }));
    }
  });

  ws.on('close', () => {
    if (currentPeerId && peers.has(currentPeerId)) {
      const peer = peers.get(currentPeerId);
      if (peer.sessionPeerId && peers.has(peer.sessionPeerId)) {
        const otherPeer = peers.get(peer.sessionPeerId);
        if (otherPeer.ws.readyState === WebSocket.OPEN) {
          otherPeer.ws.send(JSON.stringify({
            type: 'peer_disconnected',
            peerId: currentPeerId
          }));
        }
      }
      peers.delete(currentPeerId);
      console.log(`[Signaling] Unregistered Peer ID: ${currentPeerId}`);
    }
  });
});

server.listen(PORT, () => {
  console.log(`[Signaling Server] Running on ws://localhost:${PORT}`);
});
