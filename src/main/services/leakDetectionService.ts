import {
  ActiveLocationTarget,
  AppSettings,
  GeoLocationInfo,
  LeakReport,
  LeakVectorStatus,
  ProtectionLevel,
  VpnStatus
} from '../../shared/types';
import { DnsIpProtectionService } from './dnsIpProtectionService';
import { LoggingService } from './loggingService';
import { StunClientService } from './stunClientService';
import { TimezoneLocaleService } from './timezoneLocaleService';
import { WebRtcProtectionService } from './webrtcProtectionService';

/**
 * Real-time privacy leak auditing engine.
 * Evaluates 5 independent vectors:
 * 1. VPN Tunnel Presence
 * 2. WebRTC / STUN UDP Leak (live RFC 5389 STUN probe + browser OS policy check)
 * 3. DNS Leak (Smart Multi-Homed status + physical NIC DNS vs VPN DNS inspection)
 * 4. IPv6 Leak (live public IPv6 reachability vs VPN IPv6 capability)
 * 5. Timezone Alignment (Windows active TZ vs VPN/Manual target TZ)
 */
export class LeakDetectionService {
  private readonly stunClient: StunClientService;
  private readonly tzService: TimezoneLocaleService;
  private readonly webrtcService: WebRtcProtectionService;
  private readonly dnsService: DnsIpProtectionService;
  private readonly logger: LoggingService;

  constructor(
    stunClient: StunClientService,
    tzService: TimezoneLocaleService,
    webrtcService: WebRtcProtectionService,
    dnsService: DnsIpProtectionService,
    logger: LoggingService
  ) {
    this.stunClient = stunClient;
    this.tzService = tzService;
    this.webrtcService = webrtcService;
    this.dnsService = dnsService;
    this.logger = logger;
  }

  public async runAudit(
    geoIp: GeoLocationInfo | null,
    vpnStatus: VpnStatus,
    activeTarget: ActiveLocationTarget | null,
    settings: AppSettings
  ): Promise<LeakReport> {
    const [stunResult, systemTimezone, webrtcPolicyActive, smhnrDisabled] = await Promise.all([
      this.stunClient.probeStunServers(2800),
      this.tzService.getCurrentWindowsTimezone(),
      this.webrtcService.isPolicyActive(),
      this.dnsService.isSmartMultiHomedDisabled()
    ]);

    // 1. VPN Status
    const vpn: LeakVectorStatus = vpnStatus.connected
      ? {
          status: 'protected',
          title: 'VPN Tunnel',
          summary: `Connected (${vpnStatus.adapterName})`,
          details: `Active VPN interface ${vpnStatus.adapterDescription ?? vpnStatus.adapterName} (${vpnStatus.vpnIpv4 ?? vpnStatus.vpnIpv6 ?? 'active'}).`
        }
      : {
          status: 'warning',
          title: 'VPN Tunnel',
          summary: 'No VPN detected',
          details: 'No active VPN tunnel interface detected. Your real ISP public IP may be exposed.'
        };

    // 2. WebRTC / STUN Leak Check
    let webrtc: LeakVectorStatus;
    if (!stunResult.success) {
      webrtc = {
        status: 'protected',
        title: 'WebRTC / STUN',
        summary: 'STUN UDP blocked',
        details: `Outbound UDP STUN timed out (${stunResult.server}).${webrtcPolicyActive ? ' Browser WebRTC policies active.' : ''}`
      };
    } else if (geoIp && stunResult.reflexiveIp && stunResult.reflexiveIp !== geoIp.ip) {
      webrtc = {
        status: 'leak',
        title: 'WebRTC / STUN',
        summary: `LEAK: ${stunResult.reflexiveIp}`,
        details: `STUN reflexive IP (${stunResult.reflexiveIp}) differs from HTTP public IP (${geoIp.ip})! Enable WebRTC Protection immediately.`
      };
      this.logger.error('LeakTest', `WebRTC STUN leak detected! STUN=${stunResult.reflexiveIp} vs HTTP=${geoIp.ip}`);
    } else if (webrtcPolicyActive || settings.webrtcProtectionEnabled) {
      webrtc = {
        status: 'protected',
        title: 'WebRTC / STUN',
        summary: `Protected (${stunResult.reflexiveIp ?? 'matched'})`,
        details: `STUN IP matches public IP (${stunResult.reflexiveIp ?? 'N/A'}) and OS WebRTC protections are active.`
      };
    } else {
      webrtc = {
        status: 'warning',
        title: 'WebRTC / STUN',
        summary: 'Unprotected',
        details: `STUN matches public IP (${stunResult.reflexiveIp ?? 'N/A'}), but Browser WebRTC Policies & STUN Firewall are OFF.`
      };
    }

    // 3. DNS Leak Check
    const physicalDnsList = vpnStatus.physicalAdapters.flatMap((a) => a.dnsServers);
    let dns: LeakVectorStatus;
    if (!vpnStatus.connected) {
      dns = {
        status: 'warning',
        title: 'DNS Routing',
        summary: 'Using ISP/Local DNS',
        details: `No VPN tunnel detected. Active physical DNS servers: ${physicalDnsList.slice(0, 3).join(', ') || 'Auto'}.`
      };
    } else if (settings.dnsIpProtectionEnabled && smhnrDisabled) {
      dns = {
        status: 'protected',
        title: 'DNS Routing',
        summary: 'Forced via VPN',
        details: `Smart Multi-Homed disabled & physical NIC port 53 blocked. VPN DNS: ${vpnStatus.vpnDnsServers.join(', ') || 'Tunnel default'}.`
      };
    } else if (!smhnrDisabled && physicalDnsList.length > 0) {
      dns = {
        status: 'leak',
        title: 'DNS Routing',
        summary: 'Potential DNS leak',
        details: `Windows Smart Multi-Homed Name Resolution is enabled while physical adapters hold DNS (${physicalDnsList.slice(0, 2).join(', ')}). Enable DNS Leak Protection.`
      };
      this.logger.warn('LeakTest', 'Potential Windows Smart Multi-Homed DNS leak detected.');
    } else {
      dns = {
        status: 'protected',
        title: 'DNS Routing',
        summary: 'VPN DNS active',
        details: `VPN DNS servers: ${vpnStatus.vpnDnsServers.join(', ') || 'Configured by tunnel'}.`
      };
    }

    // 4. IPv6 Leak Check
    let ipv6: LeakVectorStatus;
    if (geoIp?.ipv6 && vpnStatus.connected && !vpnStatus.vpnIpv6) {
      ipv6 = {
        status: 'leak',
        title: 'IPv6 Leak',
        summary: `LEAK: ${geoIp.ipv6}`,
        details: `Public IPv6 (${geoIp.ipv6}) is reachable outside your IPv4-only VPN tunnel! Enable DNS & IPv6 Leak Protection.`
      };
      this.logger.error('LeakTest', `IPv6 leak detected outside IPv4 VPN: ${geoIp.ipv6}`);
    } else if (geoIp?.ipv6) {
      ipv6 = {
        status: vpnStatus.connected ? 'protected' : 'warning',
        title: 'IPv6 Leak',
        summary: vpnStatus.connected ? 'Routed via VPN IPv6' : 'Public IPv6 exposed',
        details: `Detected public IPv6: ${geoIp.ipv6}.`
      };
    } else {
      ipv6 = {
        status: 'protected',
        title: 'IPv6 Leak',
        summary: 'No IPv6 leak',
        details: 'Public IPv6 is unreachable or blocked by GeoShield firewall.'
      };
    }

    // 5. Timezone Alignment Check
    const targetTz = activeTarget?.windowsTimezone ?? geoIp?.windowsTimezone ?? null;
    let timezone: LeakVectorStatus;
    if (!targetTz) {
      timezone = {
        status: 'unknown',
        title: 'Timezone Sync',
        summary: systemTimezone,
        details: 'No target timezone available yet.'
      };
    } else if (systemTimezone.toLowerCase() === targetTz.toLowerCase()) {
      timezone = {
        status: 'protected',
        title: 'Timezone Sync',
        summary: 'Matched',
        details: `Windows timezone (${systemTimezone}) matches target location timezone.`
      };
    } else {
      timezone = {
        status: 'leak',
        title: 'Timezone Sync',
        summary: 'Mismatch',
        details: `System is "${systemTimezone}" but target location expects "${targetTz}". Websites can correlate this mismatch.`
      };
    }

    const vectors = [vpn, webrtc, dns, ipv6, timezone];
    let overall: ProtectionLevel = 'protected';
    if (vectors.some((v) => v.status === 'leak')) {
      overall = 'leak';
    } else if (vectors.some((v) => v.status === 'warning')) {
      overall = 'warning';
    }

    return {
      overall,
      vpn,
      webrtc,
      dns,
      ipv6,
      timezone,
      stunResult,
      systemTimezone,
      targetTimezone: targetTz,
      checkedAt: new Date().toISOString()
    };
  }
}
