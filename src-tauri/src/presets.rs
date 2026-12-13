use crate::geo_data::{ALL_COUNTRY_METADATA, CLDR_IANA_TO_WINDOWS_TZ, WINDOWS_TZ_STD_OFFSETS};
use crate::models::LocationPreset;

pub struct CountryMetadata {
    pub windows_geo_id: i32,
    pub locale: &'static str,
}

struct RawPreset(
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    f64,
    f64,
    &'static str,
    &'static str,
    &'static str,
    i32,
);

pub fn location_presets() -> Vec<LocationPreset> {
    const RAW: &[RawPreset] = &[
        // North America
        RawPreset("us-nyc", "United States — New York", "United States", "US", "New York", 40.7128, -74.006, "America/New_York", "Eastern Standard Time", "en-US", 244),
        RawPreset("us-lax", "United States — Los Angeles", "United States", "US", "Los Angeles", 34.0522, -118.2437, "America/Los_Angeles", "Pacific Standard Time", "en-US", 244),
        RawPreset("us-chi", "United States — Chicago", "United States", "US", "Chicago", 41.8781, -87.6298, "America/Chicago", "Central Standard Time", "en-US", 244),
        RawPreset("us-mia", "United States — Miami", "United States", "US", "Miami", 25.7617, -80.1918, "America/New_York", "Eastern Standard Time", "en-US", 244),
        RawPreset("us-den", "United States — Denver", "United States", "US", "Denver", 39.7392, -104.9903, "America/Denver", "Mountain Standard Time", "en-US", 244),
        RawPreset("us-dal", "United States — Dallas", "United States", "US", "Dallas", 32.7767, -96.797, "America/Chicago", "Central Standard Time", "en-US", 244),
        RawPreset("us-sea", "United States — Seattle", "United States", "US", "Seattle", 47.6062, -122.3321, "America/Los_Angeles", "Pacific Standard Time", "en-US", 244),
        RawPreset("us-sjc", "United States — San Jose", "United States", "US", "San Jose", 37.3382, -121.8863, "America/Los_Angeles", "Pacific Standard Time", "en-US", 244),
        RawPreset("ca-tor", "Canada — Toronto", "Canada", "CA", "Toronto", 43.6532, -79.3832, "America/Toronto", "Eastern Standard Time", "en-CA", 39),
        RawPreset("ca-mtl", "Canada — Montreal", "Canada", "CA", "Montreal", 45.5017, -73.5673, "America/Toronto", "Eastern Standard Time", "fr-CA", 39),
        RawPreset("ca-van", "Canada — Vancouver", "Canada", "CA", "Vancouver", 49.2827, -123.1207, "America/Vancouver", "Pacific Standard Time", "en-CA", 39),
        RawPreset("mx-mex", "Mexico — Mexico City", "Mexico", "MX", "Mexico City", 19.4326, -99.1332, "America/Mexico_City", "Central Standard Time (Mexico)", "es-MX", 166),
        // Europe
        RawPreset("gb-lon", "United Kingdom — London", "United Kingdom", "GB", "London", 51.5074, -0.1278, "Europe/London", "GMT Standard Time", "en-GB", 242),
        RawPreset("gb-man", "United Kingdom — Manchester", "United Kingdom", "GB", "Manchester", 53.4808, -2.2426, "Europe/London", "GMT Standard Time", "en-GB", 242),
        RawPreset("de-fra", "Germany — Frankfurt", "Germany", "DE", "Frankfurt", 50.1109, 8.6821, "Europe/Berlin", "W. Europe Standard Time", "de-DE", 94),
        RawPreset("de-ber", "Germany — Berlin", "Germany", "DE", "Berlin", 52.52, 13.405, "Europe/Berlin", "W. Europe Standard Time", "de-DE", 94),
        RawPreset("de-muc", "Germany — Munich", "Germany", "DE", "Munich", 48.1351, 11.582, "Europe/Berlin", "W. Europe Standard Time", "de-DE", 94),
        RawPreset("nl-ams", "Netherlands — Amsterdam", "Netherlands", "NL", "Amsterdam", 52.3676, 4.9041, "Europe/Amsterdam", "W. Europe Standard Time", "nl-NL", 176),
        RawPreset("ch-zrh", "Switzerland — Zurich", "Switzerland", "CH", "Zurich", 47.3769, 8.5417, "Europe/Zurich", "W. Europe Standard Time", "de-CH", 223),
        RawPreset("ch-gva", "Switzerland — Geneva", "Switzerland", "CH", "Geneva", 46.2044, 6.1432, "Europe/Zurich", "W. Europe Standard Time", "fr-CH", 223),
        RawPreset("fr-par", "France — Paris", "France", "FR", "Paris", 48.8566, 2.3522, "Europe/Paris", "Romance Standard Time", "fr-FR", 84),
        RawPreset("be-bru", "Belgium — Brussels", "Belgium", "BE", "Brussels", 50.8503, 4.3517, "Europe/Brussels", "Romance Standard Time", "nl-BE", 21),
        RawPreset("se-sto", "Sweden — Stockholm", "Sweden", "SE", "Stockholm", 59.3293, 18.0686, "Europe/Stockholm", "W. Europe Standard Time", "sv-SE", 221),
        RawPreset("no-osl", "Norway — Oslo", "Norway", "NO", "Oslo", 59.9139, 10.7522, "Europe/Oslo", "W. Europe Standard Time", "nb-NO", 177),
        RawPreset("dk-cph", "Denmark — Copenhagen", "Denmark", "DK", "Copenhagen", 55.6761, 12.5683, "Europe/Copenhagen", "Romance Standard Time", "da-DK", 61),
        RawPreset("fi-hel", "Finland — Helsinki", "Finland", "FI", "Helsinki", 60.1699, 24.9384, "Europe/Helsinki", "FLE Standard Time", "fi-FI", 77),
        RawPreset("is-rek", "Iceland — Reykjavik", "Iceland", "IS", "Reykjavik", 64.1466, -21.9426, "Atlantic/Reykjavik", "Greenwich Standard Time", "is-IS", 110),
        RawPreset("ie-dub", "Ireland — Dublin", "Ireland", "IE", "Dublin", 53.3498, -6.2603, "Europe/Dublin", "GMT Standard Time", "en-IE", 68),
        RawPreset("es-mad", "Spain — Madrid", "Spain", "ES", "Madrid", 40.4168, -3.7038, "Europe/Madrid", "Romance Standard Time", "es-ES", 217),
        RawPreset("pt-lis", "Portugal — Lisbon", "Portugal", "PT", "Lisbon", 38.7223, -9.1393, "Europe/Lisbon", "GMT Standard Time", "pt-PT", 193),
        RawPreset("it-mil", "Italy — Milan", "Italy", "IT", "Milan", 45.4642, 9.19, "Europe/Rome", "W. Europe Standard Time", "it-IT", 118),
        RawPreset("at-vie", "Austria — Vienna", "Austria", "AT", "Vienna", 48.2082, 16.3738, "Europe/Vienna", "W. Europe Standard Time", "de-AT", 14),
        RawPreset("cz-prg", "Czechia — Prague", "Czechia", "CZ", "Prague", 50.0755, 14.4378, "Europe/Prague", "Central Europe Standard Time", "cs-CZ", 75),
        RawPreset("pl-waw", "Poland — Warsaw", "Poland", "PL", "Warsaw", 52.2297, 21.0122, "Europe/Warsaw", "Central European Standard Time", "pl-PL", 191),
        RawPreset("ro-buh", "Romania — Bucharest", "Romania", "RO", "Bucharest", 44.4268, 26.1025, "Europe/Bucharest", "GTB Standard Time", "ro-RO", 200),
        RawPreset("gr-ath", "Greece — Athens", "Greece", "GR", "Athens", 37.9838, 23.7275, "Europe/Athens", "GTB Standard Time", "el-GR", 98),
        RawPreset("bg-sof", "Bulgaria — Sofia", "Bulgaria", "BG", "Sofia", 42.6977, 23.3219, "Europe/Sofia", "FLE Standard Time", "bg-BG", 35),
        RawPreset("ua-iev", "Ukraine — Kyiv", "Ukraine", "UA", "Kyiv", 50.4501, 30.5234, "Europe/Kyiv", "FLE Standard Time", "uk-UA", 241),
        RawPreset("tr-ist", "Turkey — Istanbul", "Turkey", "TR", "Istanbul", 41.0082, 28.9784, "Europe/Istanbul", "Turkey Standard Time", "tr-TR", 235),
        // Middle East & Africa
        RawPreset("ae-dxb", "United Arab Emirates — Dubai", "United Arab Emirates", "AE", "Dubai", 25.2048, 55.2708, "Asia/Dubai", "Arabian Standard Time", "ar-AE", 224),
        RawPreset("il-tlv", "Israel — Tel Aviv", "Israel", "IL", "Tel Aviv", 32.0853, 34.7818, "Asia/Jerusalem", "Israel Standard Time", "he-IL", 117),
        RawPreset("qa-doh", "Qatar — Doha", "Qatar", "QA", "Doha", 25.2854, 51.531, "Asia/Qatar", "Arab Standard Time", "ar-QA", 197),
        RawPreset("za-jnb", "South Africa — Johannesburg", "South Africa", "ZA", "Johannesburg", -26.2041, 28.0473, "Africa/Johannesburg", "South Africa Standard Time", "en-ZA", 209),
        // Asia-Pacific
        RawPreset("sg-sin", "Singapore — Singapore", "Singapore", "SG", "Singapore", 1.3521, 103.8198, "Asia/Singapore", "Singapore Standard Time", "en-SG", 215),
        RawPreset("jp-tyo", "Japan — Tokyo", "Japan", "JP", "Tokyo", 35.6762, 139.6503, "Asia/Tokyo", "Tokyo Standard Time", "ja-JP", 122),
        RawPreset("kr-sel", "South Korea — Seoul", "South Korea", "KR", "Seoul", 37.5665, 126.978, "Asia/Seoul", "Korea Standard Time", "ko-KR", 134),
        RawPreset("hk-hkg", "Hong Kong — Hong Kong", "Hong Kong", "HK", "Hong Kong", 22.3193, 114.1694, "Asia/Hong_Kong", "China Standard Time", "zh-HK", 104),
        RawPreset("tw-tpe", "Taiwan — Taipei", "Taiwan", "TW", "Taipei", 25.033, 121.5654, "Asia/Taipei", "Taipei Standard Time", "zh-TW", 237),
        RawPreset("th-bkk", "Thailand — Bangkok", "Thailand", "TH", "Bangkok", 13.7563, 100.5018, "Asia/Bangkok", "SE Asia Standard Time", "th-TH", 227),
        RawPreset("my-kul", "Malaysia — Kuala Lumpur", "Malaysia", "MY", "Kuala Lumpur", 3.139, 101.6869, "Asia/Kuala_Lumpur", "Singapore Standard Time", "ms-MY", 167),
        RawPreset("id-jkt", "Indonesia — Jakarta", "Indonesia", "ID", "Jakarta", -6.2088, 106.8456, "Asia/Jakarta", "SE Asia Standard Time", "id-ID", 111),
        RawPreset("in-mum", "India — Mumbai", "India", "IN", "Mumbai", 19.076, 72.8777, "Asia/Kolkata", "India Standard Time", "en-IN", 113),
        RawPreset("au-syd", "Australia — Sydney", "Australia", "AU", "Sydney", -33.8688, 151.2093, "Australia/Sydney", "AUS Eastern Standard Time", "en-AU", 12),
        RawPreset("au-mel", "Australia — Melbourne", "Australia", "AU", "Melbourne", -37.8136, 144.9631, "Australia/Melbourne", "AUS Eastern Standard Time", "en-AU", 12),
        RawPreset("nz-akl", "New Zealand — Auckland", "New Zealand", "NZ", "Auckland", -36.8485, 174.7633, "Pacific/Auckland", "New Zealand Standard Time", "en-NZ", 183),
        // South America
        RawPreset("br-sao", "Brazil — Sao Paulo", "Brazil", "BR", "Sao Paulo", -23.5505, -46.6333, "America/Sao_Paulo", "E. South America Standard Time", "pt-BR", 32),
        RawPreset("ar-bue", "Argentina — Buenos Aires", "Argentina", "AR", "Buenos Aires", -34.6037, -58.3816, "America/Argentina/Buenos_Aires", "Argentina Standard Time", "es-AR", 11),
        RawPreset("cl-scl", "Chile — Santiago", "Chile", "CL", "Santiago", -33.4489, -70.6693, "America/Santiago", "Pacific SA Standard Time", "es-CL", 46),
        RawPreset("co-bog", "Colombia — Bogota", "Colombia", "CO", "Bogota", 4.711, -74.0721, "America/Bogota", "SA Pacific Standard Time", "es-CO", 51),
    ];

    RAW.iter()
        .map(|r| LocationPreset {
            id: r.0.to_string(),
            label: r.1.to_string(),
            country: r.2.to_string(),
            country_code: r.3.to_string(),
            city: r.4.to_string(),
            latitude: r.5,
            longitude: r.6,
            iana_timezone: r.7.to_string(),
            windows_timezone: r.8.to_string(),
            locale: r.9.to_string(),
            windows_geo_id: r.10,
        })
        .collect()
}

/// Authoritative Unicode CLDR IANA -> Windows Timezone lookup (469+ zones, case-insensitive).
pub fn iana_to_windows_timezone(iana: &str) -> Option<&'static str> {
    let trimmed = iana.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Ok(idx) = CLDR_IANA_TO_WINDOWS_TZ.binary_search_by_key(&trimmed, |&(k, _)| k) {
        return Some(CLDR_IANA_TO_WINDOWS_TZ[idx].1);
    }
    CLDR_IANA_TO_WINDOWS_TZ
        .iter()
        .find(|&&(k, _)| k.eq_ignore_ascii_case(trimmed))
        .map(|&(_, v)| v)
}

/// Official Windows Time Zone standard UTC offset in minutes (east positive) across all 144 zones.
pub fn windows_tz_std_offset(win_tz: &str) -> Option<i32> {
    let trimmed = win_tz.trim();
    if trimmed.is_empty() {
        return None;
    }
    WINDOWS_TZ_STD_OFFSETS
        .iter()
        .find(|&&(k, _)| k.eq_ignore_ascii_case(trimmed))
        .map(|&(_, v)| v)
}

/// Authoritative Microsoft Windows GeoID + BCP-47 Locale lookup for all 249 ISO 3166-1 countries.
pub fn get_country_metadata(country_code: &str) -> CountryMetadata {
    let upper = country_code.trim().to_uppercase();
    if let Ok(idx) = ALL_COUNTRY_METADATA.binary_search_by_key(&upper.as_str(), |&(k, _, _)| k) {
        let (_, geo_id, locale) = ALL_COUNTRY_METADATA[idx];
        return CountryMetadata {
            windows_geo_id: geo_id,
            locale,
        };
    }
    CountryMetadata {
        windows_geo_id: 244,
        locale: "en-US",
    }
}
