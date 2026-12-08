import { randomUUID } from 'node:crypto';
import fs from 'node:fs/promises';
import { LogEntry, LogSeverity } from '../../shared/types';

export type LogListener = (entry: LogEntry) => void;

export class LoggingService {
  private readonly maxEntries: number;
  private entries: LogEntry[] = [];
  private listeners: Set<LogListener> = new Set();

  constructor(maxEntries = 300) {
    this.maxEntries = maxEntries;
  }

  public subscribe(listener: LogListener): () => void {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  }

  public log(severity: LogSeverity, category: string, message: string): LogEntry {
    const entry: LogEntry = {
      id: randomUUID(),
      timestamp: new Date().toISOString(),
      severity,
      category,
      message
    };

    this.entries.unshift(entry);
    if (this.entries.length > this.maxEntries) {
      this.entries.length = this.maxEntries;
    }

    for (const listener of this.listeners) {
      try {
        listener(entry);
      } catch {
        // Ignore renderer listener disconnects
      }
    }

    return entry;
  }

  public info(category: string, message: string): LogEntry {
    return this.log('info', category, message);
  }

  public success(category: string, message: string): LogEntry {
    return this.log('success', category, message);
  }

  public warn(category: string, message: string): LogEntry {
    return this.log('warn', category, message);
  }

  public error(category: string, message: string): LogEntry {
    return this.log('error', category, message);
  }

  public getEntries(): LogEntry[] {
    return [...this.entries];
  }

  public clear(): void {
    this.entries = [];
  }

  public async exportToFile(filePath: string): Promise<void> {
    const lines = [...this.entries]
      .reverse()
      .map((e) => `[${e.timestamp}] [${e.severity.toUpperCase()}] [${e.category}] ${e.message}`);
    await fs.writeFile(filePath, lines.join('\r\n'), 'utf8');
  }
}
