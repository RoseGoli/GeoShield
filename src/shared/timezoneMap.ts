/**
 * Comprehensive IANA Timezone -> Windows Timezone ID lookup table,
 * plus reverse mapping and country-code to Windows GeoID + default locale helpers.
 */

export const IANA_TO_WINDOWS_TZ: Record<string, string> = {
  // UTC / GMT
  'UTC': 'UTC',
  'Etc/UTC': 'UTC',
  'Etc/GMT': 'UTC',
  'Europe/London': 'GMT Standard Time',
  'Europe/Dublin': 'GMT Standard Time',
  'Europe/Lisbon': 'GMT Standard Time',
  'Atlantic/Reykjavik': 'Greenwich Standard Time',
  'Atlantic/Canary': 'GMT Standard Time',

  // Western & Central Europe
  'Europe/Berlin': 'W. Europe Standard Time',
  'Europe/Amsterdam': 'W. Europe Standard Time',
  'Europe/Zurich': 'W. Europe Standard Time',
  'Europe/Vienna': 'W. Europe Standard Time',
  'Europe/Rome': 'W. Europe Standard Time',
  'Europe/Stockholm': 'W. Europe Standard Time',
  'Europe/Oslo': 'W. Europe Standard Time',
  'Europe/Luxembourg': 'W. Europe Standard Time',
  'Europe/Paris': 'Romance Standard Time',
  'Europe/Brussels': 'Romance Standard Time',
  'Europe/Madrid': 'Romance Standard Time',
  'Europe/Copenhagen': 'Romance Standard Time',
  'Europe/Warsaw': 'Central European Standard Time',
  'Europe/Prague': 'Central Europe Standard Time',
  'Europe/Budapest': 'Central Europe Standard Time',
  'Europe/Belgrade': 'Central Europe Standard Time',
  'Europe/Zagreb': 'Central European Standard Time',

  // Eastern Europe & Eurasia
  'Europe/Helsinki': 'FLE Standard Time',
  'Europe/Tallinn': 'FLE Standard Time',
  'Europe/Riga': 'FLE Standard Time',
  'Europe/Vilnius': 'FLE Standard Time',
  'Europe/Kyiv': 'FLE Standard Time',
  'Europe/Kiev': 'FLE Standard Time',
  'Europe/Sofia': 'FLE Standard Time',
  'Europe/Athens': 'GTB Standard Time',
  'Europe/Bucharest': 'GTB Standard Time',
  'Europe/Istanbul': 'Turkey Standard Time',
  'Europe/Moscow': 'Russian Standard Time',
  'Asia/Dubai': 'Arabian Standard Time',
  'Asia/Riyadh': 'Arab Standard Time',
  'Asia/Jerusalem': 'Israel Standard Time',
  'Asia/Tehran': 'Iran Standard Time',
  'Asia/Baku': 'Azerbaijan Standard Time',
  'Asia/Tbilisi': 'Georgian Standard Time',
  'Asia/Yerevan': 'Caucasus Standard Time',

  // North America
  'America/New_York': 'Eastern Standard Time',
  'America/Toronto': 'Eastern Standard Time',
  'America/Detroit': 'Eastern Standard Time',
  'America/Montreal': 'Eastern Standard Time',
  'America/Chicago': 'Central Standard Time',
  'America/Dallas': 'Central Standard Time',
  'America/Winnipeg': 'Central Standard Time',
  'America/Mexico_City': 'Central Standard Time (Mexico)',
  'America/Denver': 'Mountain Standard Time',
  'America/Edmonton': 'Mountain Standard Time',
  'America/Phoenix': 'US Mountain Standard Time',
  'America/Los_Angeles': 'Pacific Standard Time',
  'America/Vancouver': 'Pacific Standard Time',
  'America/Tijuana': 'Pacific Standard Time (Mexico)',
  'America/Anchorage': 'Alaskan Standard Time',
  'Pacific/Honolulu': 'Hawaiian Standard Time',
  'America/Halifax': 'Atlantic Standard Time',
  'America/St_Johns': 'Newfoundland Standard Time',

  // South America
  'America/Sao_Paulo': 'E. South America Standard Time',
  'America/Argentina/Buenos_Aires': 'Argentina Standard Time',
  'America/Santiago': 'Pacific SA Standard Time',
  'America/Bogota': 'SA Pacific Standard Time',
  'America/Lima': 'SA Pacific Standard Time',
  'America/Caracas': 'Venezuela Standard Time',

  // Asia
  'Asia/Kolkata': 'India Standard Time',
  'Asia/Calcutta': 'India Standard Time',
  'Asia/Karachi': 'Pakistan Standard Time',
  'Asia/Dhaka': 'Bangladesh Standard Time',
  'Asia/Bangkok': 'SE Asia Standard Time',
  'Asia/Ho_Chi_Minh': 'SE Asia Standard Time',
  'Asia/Jakarta': 'SE Asia Standard Time',
  'Asia/Singapore': 'Singapore Standard Time',
  'Asia/Kuala_Lumpur': 'Singapore Standard Time',
  'Asia/Hong_Kong': 'China Standard Time',
  'Asia/Shanghai': 'China Standard Time',
  'Asia/Taipei': 'Taipei Standard Time',
  'Asia/Manila': 'Singapore Standard Time',
  'Asia/Tokyo': 'Tokyo Standard Time',
  'Asia/Seoul': 'Korea Standard Time',

  // Oceania
  'Australia/Sydney': 'AUS Eastern Standard Time',
  'Australia/Melbourne': 'AUS Eastern Standard Time',
  'Australia/Brisbane': 'E. Australia Standard Time',
  'Australia/Adelaide': 'Cen. Australia Standard Time',
  'Australia/Perth': 'W. Australia Standard Time',
  'Pacific/Auckland': 'New Zealand Standard Time',

  // Africa
  'Africa/Cairo': 'Egypt Standard Time',
  'Africa/Johannesburg': 'South Africa Standard Time',
  'Africa/Lagos': 'W. Central Africa Standard Time',
  'Africa/Nairobi': 'E. Africa Standard Time',
  'Africa/Casablanca': 'Morocco Standard Time'
};

export interface CountryMetadata {
  windowsGeoId: number;
  locale: string;
}

/**
 * ISO 3166-1 alpha-2 country code -> Windows GeoID (Nation) & BCP-47 Locale.
 * Reference: Microsoft Table of Geographical Locations (GeoID).
 */
export const COUNTRY_METADATA: Record<string, CountryMetadata> = {
  US: { windowsGeoId: 244, locale: 'en-US' },
  GB: { windowsGeoId: 242, locale: 'en-GB' },
  CA: { windowsGeoId: 39, locale: 'en-CA' },
  DE: { windowsGeoId: 94, locale: 'de-DE' },
  NL: { windowsGeoId: 176, locale: 'nl-NL' },
  CH: { windowsGeoId: 223, locale: 'de-CH' },
  FR: { windowsGeoId: 84, locale: 'fr-FR' },
  SE: { windowsGeoId: 221, locale: 'sv-SE' },
  NO: { windowsGeoId: 177, locale: 'nb-NO' },
  FI: { windowsGeoId: 77, locale: 'fi-FI' },
  DK: { windowsGeoId: 61, locale: 'da-DK' },
  IE: { windowsGeoId: 68, locale: 'en-IE' },
  ES: { windowsGeoId: 217, locale: 'es-ES' },
  IT: { windowsGeoId: 118, locale: 'it-IT' },
  AT: { windowsGeoId: 14, locale: 'de-AT' },
  BE: { windowsGeoId: 21, locale: 'nl-BE' },
  PL: { windowsGeoId: 191, locale: 'pl-PL' },
  CZ: { windowsGeoId: 75, locale: 'cs-CZ' },
  RO: { windowsGeoId: 200, locale: 'ro-RO' },
  PT: { windowsGeoId: 193, locale: 'pt-PT' },
  IS: { windowsGeoId: 110, locale: 'is-IS' },
  GR: { windowsGeoId: 98, locale: 'el-GR' },
  TR: { windowsGeoId: 235, locale: 'tr-TR' },
  AE: { windowsGeoId: 224, locale: 'ar-AE' },
  IL: { windowsGeoId: 117, locale: 'he-IL' },
  JP: { windowsGeoId: 122, locale: 'ja-JP' },
  KR: { windowsGeoId: 134, locale: 'ko-KR' },
  SG: { windowsGeoId: 215, locale: 'en-SG' },
  HK: { windowsGeoId: 104, locale: 'zh-HK' },
  TW: { windowsGeoId: 237, locale: 'zh-TW' },
  IN: { windowsGeoId: 113, locale: 'en-IN' },
  AU: { windowsGeoId: 12, locale: 'en-AU' },
  NZ: { windowsGeoId: 183, locale: 'en-NZ' },
  BR: { windowsGeoId: 32, locale: 'pt-BR' },
  AR: { windowsGeoId: 11, locale: 'es-AR' },
  MX: { windowsGeoId: 166, locale: 'es-MX' },
  CL: { windowsGeoId: 46, locale: 'es-CL' },
  ZA: { windowsGeoId: 209, locale: 'en-ZA' },
  UA: { windowsGeoId: 241, locale: 'uk-UA' }
};

export function ianaToWindowsTimezone(ianaTimezone: string | null | undefined): string | null {
  if (!ianaTimezone) return null;
  const trimmed = ianaTimezone.trim();
  if (IANA_TO_WINDOWS_TZ[trimmed]) {
    return IANA_TO_WINDOWS_TZ[trimmed];
  }
  // Case-insensitive match fallback
  const lower = trimmed.toLowerCase();
  for (const [key, value] of Object.entries(IANA_TO_WINDOWS_TZ)) {
    if (key.toLowerCase() === lower) {
      return value;
    }
  }
  return null;
}

export function getCountryMetadata(countryCode: string | null | undefined): CountryMetadata {
  if (!countryCode) return { windowsGeoId: 244, locale: 'en-US' };
  const upper = countryCode.trim().toUpperCase();
  return COUNTRY_METADATA[upper] ?? { windowsGeoId: 244, locale: 'en-US' };
}
