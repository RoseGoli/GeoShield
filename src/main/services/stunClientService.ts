import dgram from 'node:dgram';
import crypto from 'node:crypto';
import { StunProbeResult } from '../../shared/types';

const STUN_MAGIC_COOKIE = 0x2112a442;
const STUN_BINDING_REQUEST = 0x0001;
const STUN_BINDING_SUCCESS = 0x0101;
const ATTR_MAPPED_ADDRESS = 0x0001;
const ATTR_XOR_MAPPED_ADDRESS = 0x0020;

interface StunServer {
  host: string;
  port: number;
}

const DEFAULT_STUN_SERVERS: StunServer[] = [
  { host: 'stun.l.google.com', port: 19302 },
  { host: 'stun.cloudflare.com', port: 3478 },
  { host: 'stun1.l.google.com', port: 19302 }
];

/**
 * Pure Node.js RFC 5389 STUN Binding Request client.
 * Sends a real UDP STUN packet (the exact protocol WebRTC ICE uses to discover
 * your public/reflexive IP) and parses XOR-MAPPED-ADDRESS / MAPPED-ADDRESS.
 *
 * If the reflexive IP returned by STUN differs from the HTTP VPN public IP,
 * WebRTC UDP traffic is leaking outside the VPN tunnel!
 * If STUN is blocked completely (timeout), WebRTC UDP leaks are blocked by firewall.
 */
export class StunClientService {
  public async probeStunServers(timeoutMs = 3000): Promise<StunProbeResult> {
    let lastResult: StunProbeResult = {
      success: false,
      server: `${DEFAULT_STUN_SERVERS[0].host}:${DEFAULT_STUN_SERVERS[0].port}`,
      reflexiveIp: null,
      reflexivePort: null,
      latencyMs: 0,
      error: 'No STUN server responded'
    };

    for (const server of DEFAULT_STUN_SERVERS) {
      const result = await this.probeSingleServer(server.host, server.port, timeoutMs);
      if (result.success) {
        return result;
      }
      lastResult = result;
    }

    return lastResult;
  }

  private probeSingleServer(host: string, port: number, timeoutMs: number): Promise<StunProbeResult> {
    return new Promise((resolve) => {
      const socket = dgram.createSocket('udp4');
      const transactionId = crypto.randomBytes(12);
      const startTime = Date.now();
      let settled = false;

      const finish = (result: StunProbeResult): void => {
        if (settled) return;
        settled = true;
        clearTimeout(timer);
        try {
          socket.removeAllListeners();
          socket.close();
        } catch {
          // Ignore close errors
        }
        resolve(result);
      };

      const timer = setTimeout(() => {
        finish({
          success: false,
          server: `${host}:${port}`,
          reflexiveIp: null,
          reflexivePort: null,
          latencyMs: Date.now() - startTime,
          error: 'STUN UDP timed out (blocked or unreachable)'
        });
      }, timeoutMs);

      socket.on('error', (err) => {
        finish({
          success: false,
          server: `${host}:${port}`,
          reflexiveIp: null,
          reflexivePort: null,
          latencyMs: Date.now() - startTime,
          error: err.message
        });
      });

      socket.on('message', (msg) => {
        const parsed = this.parseStunResponse(msg, transactionId);
        if (parsed) {
          finish({
            success: true,
            server: `${host}:${port}`,
            reflexiveIp: parsed.ip,
            reflexivePort: parsed.port,
            latencyMs: Date.now() - startTime
          });
        } else {
          finish({
            success: false,
            server: `${host}:${port}`,
            reflexiveIp: null,
            reflexivePort: null,
            latencyMs: Date.now() - startTime,
            error: 'Invalid STUN response packet'
          });
        }
      });

      // Build 20-byte RFC 5389 STUN Binding Request header
      const packet = Buffer.alloc(20);
      packet.writeUInt16BE(STUN_BINDING_REQUEST, 0);
      packet.writeUInt16BE(0, 2); // Message length = 0
      packet.writeUInt32BE(STUN_MAGIC_COOKIE, 4);
      transactionId.copy(packet, 8);

      socket.send(packet, port, host, (err) => {
        if (err) {
          finish({
            success: false,
            server: `${host}:${port}`,
            reflexiveIp: null,
            reflexivePort: null,
            latencyMs: Date.now() - startTime,
            error: err.message
          });
        }
      });
    });
  }

  private parseStunResponse(
    buf: Buffer,
    expectedTxId: Buffer
  ): { ip: string; port: number } | null {
    if (buf.length < 20) return null;

    const msgType = buf.readUInt16BE(0);
    const msgLen = buf.readUInt16BE(2);
    const magicCookie = buf.readUInt32BE(4);
    if (msgType !== STUN_BINDING_SUCCESS || magicCookie !== STUN_MAGIC_COOKIE) {
      return null;
    }

    const txId = buf.subarray(8, 20);
    if (!txId.equals(expectedTxId)) {
      return null;
    }

    let offset = 20;
    const end = Math.min(buf.length, 20 + msgLen);

    while (offset + 4 <= end) {
      const attrType = buf.readUInt16BE(offset);
      const attrLen = buf.readUInt16BE(offset + 2);
      const valueOffset = offset + 4;

      if (valueOffset + attrLen > end) break;

      if (attrType === ATTR_XOR_MAPPED_ADDRESS && attrLen >= 8) {
        const family = buf.readUInt8(valueOffset + 1);
        if (family === 0x01) {
          // IPv4
          const xPort = buf.readUInt16BE(valueOffset + 2) ^ (STUN_MAGIC_COOKIE >>> 16);
          const xAddr = (buf.readUInt32BE(valueOffset + 4) ^ STUN_MAGIC_COOKIE) >>> 0;
          const ip = [
            (xAddr >>> 24) & 0xff,
            (xAddr >>> 16) & 0xff,
            (xAddr >>> 8) & 0xff,
            xAddr & 0xff
          ].join('.');
          return { ip, port: xPort };
        }
      } else if (attrType === ATTR_MAPPED_ADDRESS && attrLen >= 8) {
        const family = buf.readUInt8(valueOffset + 1);
        if (family === 0x01) {
          const port = buf.readUInt16BE(valueOffset + 2);
          const ip = [
            buf.readUInt8(valueOffset + 4),
            buf.readUInt8(valueOffset + 5),
            buf.readUInt8(valueOffset + 6),
            buf.readUInt8(valueOffset + 7)
          ].join('.');
          return { ip, port };
        }
      }

      // Attributes are padded to 4-byte boundaries
      offset = valueOffset + attrLen + ((4 - (attrLen % 4)) % 4);
    }

    return null;
  }
}
