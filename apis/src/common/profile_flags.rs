// ISO 3166-1 alpha-2, plus XK for Kosovo.
pub const FLAG_CODES: &[&str] = &[
    "AD", "AE", "AF", "AG", "AI", "AL", "AM", "AO", "AQ", "AR", "AS", "AT", "AU", "AW", "AX", "AZ",
    "BA", "BB", "BD", "BE", "BF", "BG", "BH", "BI", "BJ", "BL", "BM", "BN", "BO", "BQ", "BR", "BS",
    "BT", "BV", "BW", "BY", "BZ", "CA", "CC", "CD", "CF", "CG", "CH", "CI", "CK", "CL", "CM", "CN",
    "CO", "CR", "CU", "CV", "CW", "CX", "CY", "CZ", "DE", "DJ", "DK", "DM", "DO", "DZ", "EC", "EE",
    "EG", "EH", "ER", "ES", "ET", "FI", "FJ", "FK", "FM", "FO", "FR", "GA", "GB", "GD", "GE", "GF",
    "GG", "GH", "GI", "GL", "GM", "GN", "GP", "GQ", "GR", "GS", "GT", "GU", "GW", "GY", "HK", "HM",
    "HN", "HR", "HT", "HU", "ID", "IE", "IL", "IM", "IN", "IO", "IQ", "IR", "IS", "IT", "JE", "JM",
    "JO", "JP", "KE", "KG", "KH", "KI", "KM", "KN", "KP", "KR", "KW", "KY", "KZ", "LA", "LB", "LC",
    "LI", "LK", "LR", "LS", "LT", "LU", "LV", "LY", "MA", "MC", "MD", "ME", "MF", "MG", "MH", "MK",
    "ML", "MM", "MN", "MO", "MP", "MQ", "MR", "MS", "MT", "MU", "MV", "MW", "MX", "MY", "MZ", "NA",
    "NC", "NE", "NF", "NG", "NI", "NL", "NO", "NP", "NR", "NU", "NZ", "OM", "PA", "PE", "PF", "PG",
    "PH", "PK", "PL", "PM", "PN", "PR", "PS", "PT", "PW", "PY", "QA", "RE", "RO", "RS", "RU", "RW",
    "SA", "SB", "SC", "SD", "SE", "SG", "SH", "SI", "SJ", "SK", "SL", "SM", "SN", "SO", "SR", "SS",
    "ST", "SV", "SX", "SY", "SZ", "TC", "TD", "TF", "TG", "TH", "TJ", "TK", "TL", "TM", "TN", "TO",
    "TR", "TT", "TV", "TW", "TZ", "UA", "UG", "UM", "US", "UY", "UZ", "VA", "VC", "VE", "VG", "VI",
    "VN", "VU", "WF", "WS", "XK", "YE", "YT", "ZA", "ZM", "ZW",
];

// Flags without an emoji in the bundled font, drawn from assets/redesign/flags.
pub const EXTRA_FLAGS: &[&str] = &["rainbow", "transgender", "black", "pirate", "chequered"];

#[cfg(any(feature = "ssr", test))]
pub fn is_profile_flag(code: &str) -> bool {
    FLAG_CODES.contains(&code) || EXTRA_FLAGS.contains(&code)
}

pub fn flag_emoji(code: &str) -> Option<String> {
    if !FLAG_CODES.contains(&code) {
        return None;
    }
    code.bytes()
        .map(|letter| char::from_u32('🇦' as u32 + u32::from(letter - b'A')))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_catalog_flags_can_be_rendered() {
        assert_eq!(flag_emoji("GB").as_deref(), Some("🇬🇧"));
        assert_eq!(flag_emoji("IT").as_deref(), Some("🇮🇹"));
        assert_eq!(flag_emoji("XK").as_deref(), Some("🇽🇰"));
        for extra in EXTRA_FLAGS {
            assert!(is_profile_flag(extra));
            assert_eq!(flag_emoji(extra), None);
        }
        for invalid in ["", "gb", "ZZ", "GBR", "🇬🇧", "<script>"] {
            assert_eq!(flag_emoji(invalid), None);
            assert!(!is_profile_flag(invalid));
        }
    }
}
