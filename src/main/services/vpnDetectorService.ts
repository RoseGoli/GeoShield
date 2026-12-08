import os from 'node:os';
import { NetworkAdapterSummary, VpnStatus } from '../../shared/types';
import { runPowerShell } from '../utils/windowsExec';
import { LoggingService } from './loggingService';

const VPN_KEYWORDS = [
  'wireguard',
  'wintun',
  'openvpn',
  'tap-windows',
  'tap-nordvpn',
  'nordlynx',
  'nordvpn',
  'protonvpn',
  'proton',
  'mullvad',
  'expressvpn',
  'surfshark',
  'cyberghost',
  'ivpn',
  'tailscale',
  'zerotier',
  'anyconnect',
  'cisco',
  'fortinet',
  'fortissl',
  'globalprotect',
  'pangp',
  'juniper',
  'pulse secure',
  'ivanti',
  'softether',
  'cloudflare warp',
  'warp',
  'windscribe',
  'private internet access',
  'pia',
  'ikev2',
  'l2tp',
  'sstp',
  'pptp',
  'wan miniport',
  'v2ray',
  'sing-box',
  'singbox',
  'clash',
  'mihomo',
  'hiddify',
  'nekoray',
  'nekobox',
  'amnezia',
  'xray',
  'outline',
  'adguard',
  'shadowsocks',
  'vpn',
  'tun'
];

const IGNORE_VIRTUAL_KEYWORDS = [
  'loopback',
  'vethernet',
  'hyper-v',
  'wsl',
  'docker',
  'vmware',
  'virtualbox',
  'bluetooth',
  'teredo',
  'isatap',
  'kernel debug'
];

const VPN_PROCESS_PATTERNS = [
  'v2ray',
  'xray',
  'sing-box',
  'clash',
  'mihomo',
  'hiddify',
  'nekoray',
  'nekobox',
  'wireguard',
  'openvpn',
  'windscribe',
  'mullvad',
  'protonvpn',
  'nordvpn',
  'expressvpn',
  'surfshark',
  'tailscaled',
  'warp-svc',
  'amnezia',
  'ivpn',
  'vpnui',
  'softether',
  'outline'
];

interface PsAdapterRow {
  Name: string;
  InterfaceDescription: string;
  Status: string;
  InterfaceIndex: number;
  IfType: number;
  HardwareInterface: boolean;
  HasDefaultRoute: boolean;
  IPv4: string[];
  IPv6: string[];
  DnsServers: string[];
}

interface PsVpnPayload {
  Adapters: PsAdapterRow[];
  VpnProcs: string[];
}

/**
 * Universal Windows VPN detector supporting all VPN protocols & clients:
 * - Named TUN/TAP/WireGuard/OpenVPN/V2Ray/Sing-Box/Clash/Commercial VPNs
 * - Windows built-in IKEv2 / L2TP / SSTP / PPTP / RAS PPP adapters
 * - Generic non-hardware Virtual/Tunnel/PPP adapters holding an active default route (0.0.0.0/0)
 * Also discovers active VPN client executable paths so the Kill Switch can whitelist reconnects.
 */
export class VpnDetectorService {
  private readonly logger: LoggingService;

  constructor(logger: LoggingService) {
    this.logger = logger;
  }

  private isIgnoredVirtual(name: string, description: string): boolean {
    const combined = `${name} ${description}`.toLowerCase();
    return IGNORE_VIRTUAL_KEYWORDS.some((kw) => combined.includes(kw));
  }

  private classifyVpn(
    name: string,
    description: string,
    ifType?: number,
    hardwareInterface?: boolean,
    hasDefaultRoute?: boolean
  ): { isVpn: boolean; reason?: string } {
    if (this.isIgnoredVirtual(name, description)) {
      return { isVpn: false };
    }

    const combined = `${name} ${description}`.toLowerCase();
    for (const keyword of VPN_KEYWORDS) {
      if (combined.includes(keyword)) {
        return { isVpn: true, reason: `Matched VPN adapter "${keyword}"` };
      }
    }

    // Universal fallback for any custom/unknown VPN protocol:
    // IfType 23 = PPP, 53 = PropVirtual, 131 = Tunnel (and not a hardware NIC)
    if (ifType === 23 || ifType === 131) {
      return { isVpn: true, reason: `Detected Windows Tunnel/PPP interface (type ${ifType})` };
    }
    if (hardwareInterface === false && hasDefaultRoute === true) {
      return { isVpn: true, reason: 'Detected active virtual tunnel holding default route' };
    }

    return { isVpn: false };
  }

  public async detectVpnStatus(): Promise<VpnStatus> {
    const now = new Date().toISOString();

    if (process.platform !== 'win32') {
      return this.fallbackNodeInterfaces(now);
    }

    const procRegex = VPN_PROCESS_PATTERNS.join('|');
    const psScript = `
$ErrorActionPreference = 'SilentlyContinue'
$defaultIfIndexes = @((Get-NetRoute -DestinationPrefix '0.0.0.0/0' | Where-Object { $_.State -ne 'Invalid' }).InterfaceIndex)
$adapters = Get-NetAdapter | Where-Object { $_.Status -eq 'Up' }
$rows = foreach ($a in $adapters) {
  $ips = Get-NetIPAddress -InterfaceIndex $a.ifIndex
  $ipv4 = @($ips | Where-Object { $_.AddressFamily -eq 'IPv4' -and $_.IPAddress -notlike '169.254.*' -and $_.IPAddress -ne '127.0.0.1' } | Select-Object -ExpandProperty IPAddress)
  $ipv6 = @($ips | Where-Object { $_.AddressFamily -eq 'IPv6' -and $_.IPAddress -notlike 'fe80:*' -and $_.IPAddress -ne '::1' } | Select-Object -ExpandProperty IPAddress)
  $dns = @((Get-DnsClientServerAddress -InterfaceIndex $a.ifIndex).ServerAddresses | Where-Object { $_ })
  [PSCustomObject]@{
    Name = $a.Name
    InterfaceDescription = $a.InterfaceDescription
    Status = [string]$a.Status
    InterfaceIndex = $a.ifIndex
    IfType = [int]$a.InterfaceType
    HardwareInterface = [bool]$a.HardwareInterface
    HasDefaultRoute = ($defaultIfIndexes -contains $a.ifIndex)
    IPv4 = $ipv4
    IPv6 = $ipv6
    DnsServers = $dns
  }
}
$vpnProcs = @(Get-Process | Where-Object { $_.ProcessName -match '${procRegex}' -and $_.Path } | Select-Object -ExpandProperty Path -Unique)
[PSCustomObject]@{
  Adapters = @($rows)
  VpnProcs = @($vpnProcs)
} | ConvertTo-Json -Depth 4 -Compress
`;

    const res = await runPowerShell(psScript, 12000);
    if (!res.ok || !res.stdout) {
      this.logger.warn('VPN', 'PowerShell adapter inspection failed; falling back to Node interfaces.');
      return this.fallbackNodeInterfaces(now);
    }

    try {
      const parsed = JSON.parse(res.stdout) as PsVpnPayload;
      const rawAdapters = Array.isArray(parsed.Adapters)
        ? parsed.Adapters
        : parsed.Adapters
          ? [parsed.Adapters]
          : [];
      const vpnProcessPaths = Array.isArray(parsed.VpnProcs)
        ? parsed.VpnProcs.filter((p): p is string => typeof p === 'string' && p.length > 0)
        : typeof parsed.VpnProcs === 'string'
          ? [parsed.VpnProcs]
          : [];

      const allAdapters: NetworkAdapterSummary[] = rawAdapters
        .filter((r) => r && r.Name)
        .map((r) => {
          const check = this.classifyVpn(
            r.Name,
            r.InterfaceDescription ?? '',
            r.IfType,
            r.HardwareInterface,
            r.HasDefaultRoute
          );
          return {
            name: r.Name,
            description: r.InterfaceDescription ?? '',
            status: r.Status ?? 'Up',
            ipv4Addresses: Array.isArray(r.IPv4) ? r.IPv4 : r.IPv4 ? [String(r.IPv4)] : [],
            ipv6Addresses: Array.isArray(r.IPv6) ? r.IPv6 : r.IPv6 ? [String(r.IPv6)] : [],
            dnsServers: Array.isArray(r.DnsServers) ? r.DnsServers : r.DnsServers ? [String(r.DnsServers)] : [],
            isVpn: check.isVpn,
            vpnReason: check.reason
          };
        });

      const activeVpn = allAdapters.find(
        (a) => a.isVpn && (a.ipv4Addresses.length > 0 || a.ipv6Addresses.length > 0)
      );

      const physicalAdapters = allAdapters.filter(
        (a) =>
          !a.isVpn &&
          !this.isIgnoredVirtual(a.name, a.description) &&
          (a.ipv4Addresses.length > 0 || a.ipv6Addresses.length > 0)
      );

      return {
        connected: Boolean(activeVpn),
        adapterName: activeVpn?.name ?? null,
        adapterDescription: activeVpn?.description ?? null,
        vpnIpv4: activeVpn?.ipv4Addresses[0] ?? null,
        vpnIpv6: activeVpn?.ipv6Addresses[0] ?? null,
        vpnDnsServers: activeVpn?.dnsServers ?? [],
        vpnProcessPaths,
        physicalAdapters,
        allAdapters,
        checkedAt: now
      };
    } catch (err) {
      this.logger.warn('VPN', `Failed to parse adapter JSON: ${String(err)}`);
      return this.fallbackNodeInterfaces(now);
    }
  }

  private fallbackNodeInterfaces(now: string): VpnStatus {
    const ifaces = os.networkInterfaces();
    const allAdapters: NetworkAdapterSummary[] = [];

    for (const [name, addrs] of Object.entries(ifaces)) {
      if (!addrs) continue;
      const ipv4 = addrs.filter((a) => !a.internal && a.family === 'IPv4').map((a) => a.address);
      const ipv6 = addrs
        .filter((a) => !a.internal && a.family === 'IPv6' && !a.address.toLowerCase().startsWith('fe80:'))
        .map((a) => a.address);
      if (ipv4.length === 0 && ipv6.length === 0) continue;

      const check = this.classifyVpn(name, name);
      allAdapters.push({
        name,
        description: name,
        status: 'Up',
        ipv4Addresses: ipv4,
        ipv6Addresses: ipv6,
        dnsServers: [],
        isVpn: check.isVpn,
        vpnReason: check.reason
      });
    }

    const activeVpn = allAdapters.find((a) => a.isVpn);
    const physicalAdapters = allAdapters.filter(
      (a) => !a.isVpn && !this.isIgnoredVirtual(a.name, a.description)
    );

    return {
      connected: Boolean(activeVpn),
      adapterName: activeVpn?.name ?? null,
      adapterDescription: activeVpn?.description ?? null,
      vpnIpv4: activeVpn?.ipv4Addresses[0] ?? null,
      vpnIpv6: activeVpn?.ipv6Addresses[0] ?? null,
      vpnDnsServers: [],
      vpnProcessPaths: [],
      physicalAdapters,
      allAdapters,
      checkedAt: now
    };
  }
}
