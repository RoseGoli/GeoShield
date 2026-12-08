import { execFile } from 'node:child_process';
import { promisify } from 'node:util';
import { RegistryBackupEntry } from '../../shared/types';

const execFileAsync = promisify(execFile);

export interface CommandResult {
  ok: boolean;
  stdout: string;
  stderr: string;
  exitCode: number;
}

/**
 * Execute a Windows binary safely using execFile (no shell interpolation).
 */
export async function runExe(
  executable: string,
  args: string[],
  timeoutMs = 15000
): Promise<CommandResult> {
  try {
    const { stdout, stderr } = await execFileAsync(executable, args, {
      timeout: timeoutMs,
      windowsHide: true,
      maxBuffer: 2 * 1024 * 1024
    });
    return {
      ok: true,
      stdout: (stdout ?? '').toString().trim(),
      stderr: (stderr ?? '').toString().trim(),
      exitCode: 0
    };
  } catch (err: unknown) {
    const e = err as { stdout?: string; stderr?: string; code?: number; message?: string };
    return {
      ok: false,
      stdout: (e.stdout ?? '').toString().trim(),
      stderr: (e.stderr ?? e.message ?? 'Command failed').toString().trim(),
      exitCode: typeof e.code === 'number' ? e.code : 1
    };
  }
}

/**
 * Execute a PowerShell script safely using Base64 EncodedCommand (UTF-16LE)
 * to eliminate quoting and shell-escaping bugs.
 */
export async function runPowerShell(script: string, timeoutMs = 20000): Promise<CommandResult> {
  const encoded = Buffer.from(script, 'utf16le').toString('base64');
  return runExe(
    'powershell.exe',
    ['-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'Bypass', '-EncodedCommand', encoded],
    timeoutMs
  );
}

/**
 * Check whether the current Node/Electron process has Windows Administrator privileges.
 */
export async function checkIsAdministrator(): Promise<boolean> {
  if (process.platform !== 'win32') return false;
  const res = await runPowerShell(
    '([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)'
  );
  return res.ok && res.stdout.toLowerCase().includes('true');
}

/**
 * Relaunch the current Electron executable with UAC elevation ("runas").
 */
export async function relaunchAsAdministrator(execPath: string, args: string[]): Promise<boolean> {
  const escapedExe = execPath.replace(/'/g, "''");
  const filteredArgs = args.filter((a) => !a.startsWith('--inspect'));
  const argList =
    filteredArgs.length > 0
      ? `-ArgumentList @(${filteredArgs.map((a) => `'${a.replace(/'/g, "''")}'`).join(',')})`
      : '';
  const script = `Start-Process -FilePath '${escapedExe}' ${argList} -Verb RunAs`;
  const res = await runPowerShell(script, 30000);
  return res.ok;
}

/**
 * Read a Windows Registry value via `reg.exe query` so we can snapshot it cleanly before modifying.
 */
export async function queryRegistryValue(
  keyPath: string,
  valueName: string
): Promise<RegistryBackupEntry> {
  const res = await runExe('reg.exe', ['query', keyPath, '/v', valueName]);
  if (!res.ok) {
    return { keyPath, valueName, existed: false };
  }

  // Output format: "    ValueName    REG_DWORD    0x1"
  const lines = res.stdout.split(/\r?\n/);
  for (const line of lines) {
    const match = line.trim().match(/^(\S+)\s+(REG_SZ|REG_DWORD)\s+(.*)$/);
    if (match && match[1].toLowerCase() === valueName.toLowerCase()) {
      const valueType = match[2] as 'REG_SZ' | 'REG_DWORD';
      let valueData = match[3].trim();
      if (valueType === 'REG_DWORD' && valueData.startsWith('0x')) {
        valueData = String(parseInt(valueData, 16));
      }
      return {
        keyPath,
        valueName,
        existed: true,
        valueType,
        valueData
      };
    }
  }

  return { keyPath, valueName, existed: false };
}

/**
 * Write a Windows Registry value via `reg.exe add`.
 */
export async function setRegistryValue(
  keyPath: string,
  valueName: string,
  valueType: 'REG_SZ' | 'REG_DWORD',
  valueData: string
): Promise<CommandResult> {
  return runExe('reg.exe', [
    'add',
    keyPath,
    '/v',
    valueName,
    '/t',
    valueType,
    '/d',
    valueData,
    '/f'
  ]);
}

/**
 * Delete a Windows Registry value via `reg.exe delete`.
 */
export async function deleteRegistryValue(
  keyPath: string,
  valueName: string
): Promise<CommandResult> {
  return runExe('reg.exe', ['delete', keyPath, '/v', valueName, '/f']);
}

/**
 * Restore a previously snapshotted Registry entry to its original state.
 */
export async function restoreRegistryEntry(entry: RegistryBackupEntry): Promise<CommandResult> {
  if (!entry.existed) {
    return deleteRegistryValue(entry.keyPath, entry.valueName);
  }
  return setRegistryValue(
    entry.keyPath,
    entry.valueName,
    entry.valueType ?? 'REG_SZ',
    entry.valueData ?? ''
  );
}

/**
 * Escape a string for safe inclusion inside single-quoted PowerShell literals.
 */
export function escapePsSingleQuoted(value: string): string {
  return value.replace(/'/g, "''");
}
