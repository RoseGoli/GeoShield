import http, { IncomingMessage, ServerResponse } from 'node:http';
import { app } from 'electron';
import { BridgeProfilePayload } from '../../shared/types';
import { LoggingService } from './loggingService';

/**
 * Localhost-only HTTP JSON bridge (127.0.0.1:47821) that serves the active spoofed
 * location and timezone profile to the included GeoShield Browser Companion extension.
 *
 * Security:
 * - Strictly bound to 127.0.0.1 (unreachable from LAN or external networks).
 * - Read-only GET endpoints (/api/health, /api/profile).
 * - Does NOT require administrator privileges.
 */
export class LocalBridgeServer {
  private readonly logger: LoggingService;
  private server: http.Server | null = null;
  private port = 47821;
  private running = false;
  private profileProvider: () => BridgeProfilePayload;

  constructor(logger: LoggingService, profileProvider: () => BridgeProfilePayload) {
    this.logger = logger;
    this.profileProvider = profileProvider;
  }

  public isRunning(): boolean {
    return this.running;
  }

  public getUrl(): string {
    return `http://127.0.0.1:${this.port}`;
  }

  public async start(port = 47821): Promise<boolean> {
    if (this.running && this.port === port) return true;
    await this.stop();
    this.port = port;

    return new Promise((resolve) => {
      const server = http.createServer((req, res) => this.handleRequest(req, res));

      server.on('error', (err) => {
        this.running = false;
        this.server = null;
        this.logger.warn('Bridge', `Local companion bridge failed on port ${port}: ${err.message}`);
        resolve(false);
      });

      server.listen(port, '127.0.0.1', () => {
        this.server = server;
        this.running = true;
        this.logger.info('Bridge', `Local browser companion bridge listening on http://127.0.0.1:${port}`);
        resolve(true);
      });
    });
  }

  public async stop(): Promise<void> {
    if (!this.server) {
      this.running = false;
      return;
    }
    const srv = this.server;
    this.server = null;
    this.running = false;
    await new Promise<void>((resolve) => {
      srv.close(() => resolve());
    });
    this.logger.info('Bridge', 'Stopped local browser companion bridge.');
  }

  private handleRequest(req: IncomingMessage, res: ServerResponse): void {
    // Allow browser extension contexts (chrome-extension://, moz-extension://) and localhost
    const origin = req.headers.origin ?? '';
    if (
      origin.startsWith('chrome-extension://') ||
      origin.startsWith('moz-extension://') ||
      origin.startsWith('http://127.0.0.1') ||
      origin.startsWith('http://localhost')
    ) {
      res.setHeader('Access-Control-Allow-Origin', origin);
    }
    res.setHeader('Access-Control-Allow-Methods', 'GET, OPTIONS');
    res.setHeader('Content-Type', 'application/json; charset=utf-8');
    res.setHeader('Cache-Control', 'no-store');

    if (req.method === 'OPTIONS') {
      res.writeHead(204);
      res.end();
      return;
    }

    if (req.method !== 'GET') {
      res.writeHead(405);
      res.end(JSON.stringify({ error: 'Method not allowed' }));
      return;
    }

    if (req.url === '/api/health') {
      res.writeHead(200);
      res.end(JSON.stringify({ status: 'ok', service: 'GeoShield', version: app.getVersion() }));
      return;
    }

    if (req.url === '/api/profile') {
      const payload = this.profileProvider();
      res.writeHead(200);
      res.end(JSON.stringify(payload));
      return;
    }

    res.writeHead(404);
    res.end(JSON.stringify({ error: 'Not found' }));
  }
}
