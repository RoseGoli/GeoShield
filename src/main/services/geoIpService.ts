import { GeoLocationInfo } from '../../shared/types';
import { ianaToWindowsTimezone } from '../../shared/timezoneMap';
import { LoggingService } from './loggingService';

interface ProviderDefinition {
  name: string;
  url: string;
  parse: (data: Record<string, unknown>) => Omit<GeoLocationInfo, 'ipv6' | 'windowsTimezone' | 'provider' | 'fetchedAt'> | null;
}

/**
 * Multi-provider GeoIP detection service with automatic failover and separate IPv6 leak probe.
 * Includes https://ip.realix.pro/api/ip as a fast, reliable high-priority provider & fallback.
 */
export class GeoIpService {
  private readonly logger: LoggingService;
  private readonly providers: ProviderDefinition[];

  constructor(logger: LoggingService) {
    this.logger = logger;
    this.providers = [
      {
        name: 'ipwho.is',
        url: 'https://ipwho.is/',
        parse: (d) => {
          if (d.success === false || typeof d.ip !== 'string') return null;
          const tz = (d.timezone as Record<string, unknown> | undefined) ?? {};
          const conn = (d.connection as Record<string, unknown> | undefined) ?? {};
          return {
            ip: d.ip,
            country: String(d.country ?? 'Unknown'),
            countryCode: String(d.country_code ?? 'US').toUpperCase(),
            region: String(d.region ?? ''),
            city: String(d.city ?? 'Unknown'),
            latitude: Number(d.latitude ?? 0),
            longitude: Number(d.longitude ?? 0),
            ianaTimezone: String(tz.id ?? 'UTC'),
            utcOffset: String(tz.utc ?? '+00:00'),
            isp: String(conn.isp ?? 'Unknown'),
            org: String(conn.org ?? ''),
            asn: conn.asn ? `AS${conn.asn}` : ''
          };
        }
      },
      {
        name: 'ip.realix.pro',
        url: 'https://ip.realix.pro/api/ip',
        parse: (d) => {
          if (d.ok !== true || !d.result || typeof d.result !== 'object') return null;
          const result = d.result as Record<string, unknown>;
          if (typeof result.ip !== 'string') return null;
          const geo = (result.geo as Record<string, unknown> | undefined) ?? {};
          const asn = (result.asn as Record<string, unknown> | undefined) ?? {};
          return {
            ip: result.ip,
            country: String(geo.country ?? 'Unknown'),
            countryCode: String(geo.country_code ?? 'US').toUpperCase(),
            region: String(geo.region ?? ''),
            city: String(geo.city ?? 'Unknown'),
            latitude: Number(geo.latitude ?? 0),
            longitude: Number(geo.longitude ?? 0),
            ianaTimezone: String(geo.timezone ?? 'UTC'),
            utcOffset: '',
            isp: String(asn.organization ?? 'Unknown'),
            org: String(asn.organization ?? ''),
            asn: asn.number ? `AS${asn.number}` : ''
          };
        }
      },
      {
        name: 'ipapi.co',
        url: 'https://ipapi.co/json/',
        parse: (d) => {
          if (d.error || typeof d.ip !== 'string') return null;
          return {
            ip: d.ip,
            country: String(d.country_name ?? 'Unknown'),
            countryCode: String(d.country_code ?? 'US').toUpperCase(),
            region: String(d.region ?? ''),
            city: String(d.city ?? 'Unknown'),
            latitude: Number(d.latitude ?? 0),
            longitude: Number(d.longitude ?? 0),
            ianaTimezone: String(d.timezone ?? 'UTC'),
            utcOffset: String(d.utc_offset ?? '+0000'),
            isp: String(d.org ?? 'Unknown'),
            org: String(d.org ?? ''),
            asn: String(d.asn ?? '')
          };
        }
      },
      {
        name: 'ip-api.com',
        url: 'http://ip-api.com/json/?fields=status,message,country,countryCode,regionName,city,lat,lon,timezone,offset,isp,org,as,query',
        parse: (d) => {
          if (d.status !== 'success' || typeof d.query !== 'string') return null;
          const offsetSeconds = Number(d.offset ?? 0);
          const sign = offsetSeconds >= 0 ? '+' : '-';
          const absH = String(Math.floor(Math.abs(offsetSeconds) / 3600)).padStart(2, '0');
          const absM = String(Math.floor((Math.abs(offsetSeconds) % 3600) / 60)).padStart(2, '0');
          return {
            ip: d.query,
            country: String(d.country ?? 'Unknown'),
            countryCode: String(d.countryCode ?? 'US').toUpperCase(),
            region: String(d.regionName ?? ''),
            city: String(d.city ?? 'Unknown'),
            latitude: Number(d.lat ?? 0),
            longitude: Number(d.lon ?? 0),
            ianaTimezone: String(d.timezone ?? 'UTC'),
            utcOffset: `${sign}${absH}:${absM}`,
            isp: String(d.isp ?? 'Unknown'),
            org: String(d.org ?? ''),
            asn: String(d.as ?? '')
          };
        }
      },
      {
        name: 'freeipapi.com',
        url: 'https://freeipapi.com/api/json',
        parse: (d) => {
          if (typeof d.ipAddress !== 'string') return null;
          const tzs = Array.isArray(d.timeZones) ? d.timeZones : [];
          return {
            ip: d.ipAddress,
            country: String(d.countryName ?? 'Unknown'),
            countryCode: String(d.countryCode ?? 'US').toUpperCase(),
            region: String(d.regionName ?? ''),
            city: String(d.cityName ?? 'Unknown'),
            latitude: Number(d.latitude ?? 0),
            longitude: Number(d.longitude ?? 0),
            ianaTimezone: String(tzs[0] ?? 'UTC'),
            utcOffset: '',
            isp: String(d.asnOrganization ?? 'Unknown'),
            org: String(d.asnOrganization ?? ''),
            asn: d.asn ? `AS${d.asn}` : ''
          };
        }
      }
    ];
  }

  private async fetchJsonWithTimeout(url: string, timeoutMs = 5000): Promise<Record<string, unknown>> {
    const controller = new AbortController();
    const timer = setTimeout(() => controller.abort(), timeoutMs);
    try {
      const response = await fetch(url, {
        method: 'GET',
        headers: {
          Accept: 'application/json',
          'User-Agent': 'GeoShield/1.2'
        },
        signal: controller.signal
      });
      if (!response.ok) {
        throw new Error(`HTTP ${response.status}`);
      }
      return (await response.json()) as Record<string, unknown>;
    } finally {
      clearTimeout(timer);
    }
  }

  public async detectPublicIpv6(): Promise<string | null> {
    const endpoints = ['https://api6.ipify.org?format=json', 'https://v6.ident.me/.json'];
    for (const url of endpoints) {
      try {
        const data = await this.fetchJsonWithTimeout(url, 3000);
        const candidate = String(data.ip ?? data.address ?? '').trim();
        if (candidate.includes(':')) {
          return candidate;
        }
      } catch {
        // Expected when IPv6 is blocked or unavailable
      }
    }
    return null;
  }

  public async fetchCurrentGeoIp(): Promise<GeoLocationInfo | null> {
    const ipv6Promise = this.detectPublicIpv6();

    for (const provider of this.providers) {
      try {
        const raw = await this.fetchJsonWithTimeout(provider.url, 5000);
        const parsed = provider.parse(raw);
        if (!parsed) {
          this.logger.warn('GeoIP', `Provider ${provider.name} returned incomplete payload; trying fallback.`);
          continue;
        }

        const ipv6 = await ipv6Promise;
        const result: GeoLocationInfo = {
          ...parsed,
          ipv6,
          windowsTimezone: ianaToWindowsTimezone(parsed.ianaTimezone),
          provider: provider.name,
          fetchedAt: new Date().toISOString()
        };

        this.logger.info(
          'GeoIP',
          `Detected public IP ${result.ip} (${result.city}, ${result.countryCode} | ${result.ianaTimezone}) via ${provider.name}.`
        );
        return result;
      } catch (err) {
        this.logger.warn('GeoIP', `Provider ${provider.name} failed (${String(err)}); trying next provider.`);
      }
    }

    this.logger.error('GeoIP', 'All GeoIP providers failed. Check internet connectivity or VPN routing.');
    return null;
  }
}
