//! Time zone support for Clock.
//!
//! "System" follows the browser's local time zone through JavaScript `Date`;
//! a chosen city uses the embedded IANA database from `chrono-tz`, including
//! DST transitions. The country/city list is a curated global set; search also
//! matches localized country names, IANA ids and common native city names.

use chrono::{Datelike, LocalResult, NaiveDate, TimeZone, Timelike, Utc};
use chrono_tz::Tz;
use rustonos_clock_core::{CivilDateTime, LocalZone, utc_from_epoch_ms};
use wasm_bindgen::JsValue;

use crate::i18n::Locale;

/// Browser-local time zone backed by JavaScript `Date`.
#[derive(Clone, Copy, Debug)]
pub struct JsZone;

impl LocalZone for JsZone {
    fn local(&self, epoch_ms: i64) -> CivilDateTime {
        let date = js_sys::Date::new(&JsValue::from_f64(epoch_ms as f64));
        let year = i32::try_from(date.get_full_year()).unwrap_or(1970);
        let month = u8::try_from(date.get_month().saturating_add(1)).unwrap_or(1);
        let day = u8::try_from(date.get_date()).unwrap_or(1);
        let hour = u8::try_from(date.get_hours()).unwrap_or(0);
        let minute = u8::try_from(date.get_minutes()).unwrap_or(0);
        let second = u8::try_from(date.get_seconds()).unwrap_or(0);
        let millisecond = u16::try_from(date.get_milliseconds()).unwrap_or(0);
        CivilDateTime::new(year, month, day, hour, minute, second, millisecond)
            .unwrap_or_else(|| utc_from_epoch_ms(epoch_ms))
    }

    fn resolve(&self, civil: CivilDateTime) -> Option<i64> {
        // JS `Date` maps constructor years 0..=99 to 1900..=1999.
        if !(100..=9999).contains(&civil.date.year) {
            return None;
        }
        let year = civil.date.year;
        let month = i32::from(civil.date.month) - 1;
        let day = i32::from(civil.date.day);
        let hour = i32::from(civil.hour);
        let minute = i32::from(civil.minute);
        let second = i32::from(civil.second);
        let date = js_sys::Date::new_with_year_month_day_hr_min_sec(
            u32::try_from(year).ok()?,
            month,
            day,
            hour,
            minute,
            second,
        );
        // In a spring-forward DST gap JS normalises the time to a different
        // hour; the mismatch tells us this wall-clock time does not exist.
        let matches = i32::try_from(date.get_full_year()).ok() == Some(year)
            && i32::try_from(date.get_month()).ok() == Some(month)
            && i32::try_from(date.get_date()).ok() == Some(day)
            && i32::try_from(date.get_hours()).ok() == Some(hour)
            && i32::try_from(date.get_minutes()).ok() == Some(minute)
            && i32::try_from(date.get_seconds()).ok() == Some(second);
        if !matches {
            return None;
        }
        finite_f64_to_i64(date.get_time())
    }
}

fn finite_f64_to_i64(value: f64) -> Option<i64> {
    if !value.is_finite() {
        return None;
    }
    let truncated = value.trunc();
    if truncated >= 9_007_199_254_740_991.0 {
        return Some(9_007_199_254_740_991);
    }
    if truncated <= -9_007_199_254_740_991.0 {
        return Some(-9_007_199_254_740_991);
    }
    Some(truncated as i64)
}

/// Either the browser/system zone or a fixed IANA zone selected in Settings.
#[derive(Clone, Copy, Debug)]
pub enum ClockZone {
    System,
    Iana(Tz),
}

impl ClockZone {
    /// Resolves a stored IANA id. Unknown/invalid ids safely mean "System".
    #[must_use]
    pub fn from_zone_id(zone_id: Option<&str>) -> Self {
        match zone_id {
            Some(id) => id
                .parse::<Tz>()
                .map(ClockZone::Iana)
                .unwrap_or(ClockZone::System),
            None => ClockZone::System,
        }
    }

    /// `None` means the system zone; otherwise the canonical IANA id.
    #[must_use]
    pub fn zone_id(self) -> Option<&'static str> {
        match self {
            ClockZone::System => None,
            ClockZone::Iana(zone) => Some(zone.name()),
        }
    }
}

impl LocalZone for ClockZone {
    fn local(&self, epoch_ms: i64) -> CivilDateTime {
        match *self {
            ClockZone::System => JsZone.local(epoch_ms),
            ClockZone::Iana(zone) => iana_local(zone, epoch_ms),
        }
    }

    fn resolve(&self, civil: CivilDateTime) -> Option<i64> {
        match *self {
            ClockZone::System => JsZone.resolve(civil),
            ClockZone::Iana(zone) => iana_resolve(zone, civil),
        }
    }
}

fn iana_local(zone: Tz, epoch_ms: i64) -> CivilDateTime {
    let converted = chrono::DateTime::<Utc>::from_timestamp_millis(epoch_ms)
        .map(|utc| utc.with_timezone(&zone))
        .and_then(|local| {
            CivilDateTime::new(
                local.year(),
                u8::try_from(local.month()).ok()?,
                u8::try_from(local.day()).ok()?,
                u8::try_from(local.hour()).ok()?,
                u8::try_from(local.minute()).ok()?,
                u8::try_from(local.second()).ok()?,
                u16::try_from(local.nanosecond() / 1_000_000).ok()?,
            )
        });
    converted.unwrap_or_else(|| utc_from_epoch_ms(epoch_ms))
}

fn iana_resolve(zone: Tz, civil: CivilDateTime) -> Option<i64> {
    let date = NaiveDate::from_ymd_opt(
        civil.date.year,
        u32::from(civil.date.month),
        u32::from(civil.date.day),
    )?;
    let naive = date.and_hms_milli_opt(
        u32::from(civil.hour),
        u32::from(civil.minute),
        u32::from(civil.second),
        u32::from(civil.millisecond),
    )?;
    match zone.from_local_datetime(&naive) {
        LocalResult::Single(datetime) => Some(datetime.timestamp_millis()),
        // Fall-back overlap: pick the first (earlier/DST) occurrence, matching
        // JsZone and the alarm engine's "ring once" rule.
        LocalResult::Ambiguous(first, _second) => Some(first.timestamp_millis()),
        // Spring-forward gap: this wall-clock time does not exist.
        LocalResult::None => None,
    }
}

/// `UTC+03:00`, `UTC+05:30`, `UTC-03:30` for any zone at a given instant.
#[must_use]
pub fn format_utc_offset(zone: &dyn LocalZone, epoch_ms: i64) -> String {
    let local = zone.local(epoch_ms);
    let offset_minutes = local
        .as_utc_ms()
        .saturating_sub(epoch_ms)
        .div_euclid(60_000);
    let sign = if offset_minutes < 0 { '-' } else { '+' };
    let total = offset_minutes.unsigned_abs();
    format!("UTC{sign}{:02}:{:02}", total / 60, total % 60)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Country {
    UnitedStates,
    Mexico,
    Canada,
    Brazil,
    Argentina,
    Portugal,
    UnitedKingdom,
    France,
    Germany,
    Spain,
    Poland,
    Nigeria,
    Egypt,
    SouthAfrica,
    Kenya,
    Turkey,
    Russia,
    UnitedArabEmirates,
    India,
    Nepal,
    Thailand,
    China,
    Japan,
    Australia,
    NewZealand,
    Kiribati,
}

impl Country {
    #[must_use]
    pub fn name(self, locale: Locale) -> &'static str {
        COUNTRY_NAMES[self as usize][locale.index()]
    }
}

/// Country names in `[ru, en, de, fr, es, pt-BR, pl, tr, zh-CN, ja-JP, ar]`.
const COUNTRY_NAMES: [[&str; 11]; 26] = [
    [
        "США",
        "United States",
        "Vereinigte Staaten",
        "États-Unis",
        "Estados Unidos",
        "Estados Unidos",
        "Stany Zjednoczone",
        "Amerika Birleşik Devletleri",
        "美国",
        "アメリカ合衆国",
        "الولايات المتحدة",
    ],
    [
        "Мексика",
        "Mexico",
        "Mexiko",
        "Mexique",
        "México",
        "México",
        "Meksyk",
        "Meksika",
        "墨西哥",
        "メキシコ",
        "المكسيك",
    ],
    [
        "Канада",
        "Canada",
        "Kanada",
        "Canada",
        "Canadá",
        "Canadá",
        "Kanada",
        "Kanada",
        "加拿大",
        "カナダ",
        "كندا",
    ],
    [
        "Бразилия",
        "Brazil",
        "Brasilien",
        "Brésil",
        "Brasil",
        "Brasil",
        "Brazylia",
        "Brezilya",
        "巴西",
        "ブラジル",
        "البرازيل",
    ],
    [
        "Аргентина",
        "Argentina",
        "Argentinien",
        "Argentine",
        "Argentina",
        "Argentina",
        "Argentyna",
        "Arjantin",
        "阿根廷",
        "アルゼンチン",
        "الأرجنتين",
    ],
    [
        "Португалия",
        "Portugal",
        "Portugal",
        "Portugal",
        "Portugal",
        "Portugal",
        "Portugalia",
        "Portekiz",
        "葡萄牙",
        "ポルトガル",
        "البرتغال",
    ],
    [
        "Великобритания",
        "United Kingdom",
        "Vereinigtes Königreich",
        "Royaume-Uni",
        "Reino Unido",
        "Reino Unido",
        "Wielka Brytania",
        "Birleşik Krallık",
        "英国",
        "イギリス",
        "المملكة المتحدة",
    ],
    [
        "Франция",
        "France",
        "Frankreich",
        "France",
        "Francia",
        "França",
        "Francja",
        "Fransa",
        "法国",
        "フランス",
        "فرنسا",
    ],
    [
        "Германия",
        "Germany",
        "Deutschland",
        "Allemagne",
        "Alemania",
        "Alemanha",
        "Niemcy",
        "Almanya",
        "德国",
        "ドイツ",
        "ألمانيا",
    ],
    [
        "Испания",
        "Spain",
        "Spanien",
        "Espagne",
        "España",
        "Espanha",
        "Hiszpania",
        "İspanya",
        "西班牙",
        "スペイン",
        "إسبانيا",
    ],
    [
        "Польша",
        "Poland",
        "Polen",
        "Pologne",
        "Polonia",
        "Polônia",
        "Polska",
        "Polonya",
        "波兰",
        "ポーランド",
        "بولندا",
    ],
    [
        "Нигерия",
        "Nigeria",
        "Nigeria",
        "Nigéria",
        "Nigeria",
        "Nigéria",
        "Nigeria",
        "Nijerya",
        "尼日利亚",
        "ナイジェリア",
        "نيجيريا",
    ],
    [
        "Египет",
        "Egypt",
        "Ägypten",
        "Égypte",
        "Egipto",
        "Egito",
        "Egipt",
        "Mısır",
        "埃及",
        "エジプト",
        "مصر",
    ],
    [
        "ЮАР",
        "South Africa",
        "Südafrika",
        "Afrique du Sud",
        "Sudáfrica",
        "África do Sul",
        "RPA",
        "Güney Afrika",
        "南非",
        "南アフリカ",
        "جنوب أفريقيا",
    ],
    [
        "Кения",
        "Kenya",
        "Kenia",
        "Kenya",
        "Kenia",
        "Quênia",
        "Kenia",
        "Kenya",
        "肯尼亚",
        "ケニア",
        "كينيا",
    ],
    [
        "Турция",
        "Türkiye",
        "Türkei",
        "Turquie",
        "Turquía",
        "Turquia",
        "Turcja",
        "Türkiye",
        "土耳其",
        "トルコ",
        "تركيا",
    ],
    [
        "Россия",
        "Russia",
        "Russland",
        "Russie",
        "Rusia",
        "Rússia",
        "Rosja",
        "Rusya",
        "俄罗斯",
        "ロシア",
        "روسيا",
    ],
    [
        "ОАЭ",
        "United Arab Emirates",
        "Vereinigte Arabische Emirate",
        "Émirats arabes unis",
        "Emiratos Árabes Unidos",
        "Emirados Árabes Unidos",
        "Zjednoczone Emiraty Arabskie",
        "Birleşik Arap Emirlikleri",
        "阿联酋",
        "アラブ首長国連邦",
        "الإمارات العربية المتحدة",
    ],
    [
        "Индия",
        "India",
        "Indien",
        "Inde",
        "India",
        "Índia",
        "Indie",
        "Hindistan",
        "印度",
        "インド",
        "الهند",
    ],
    [
        "Непал",
        "Nepal",
        "Nepal",
        "Népal",
        "Nepal",
        "Nepal",
        "Nepal",
        "Nepal",
        "尼泊尔",
        "ネパール",
        "نيبال",
    ],
    [
        "Таиланд",
        "Thailand",
        "Thailand",
        "Thaïlande",
        "Tailandia",
        "Tailândia",
        "Tajlandia",
        "Tayland",
        "泰国",
        "タイ",
        "تايلاند",
    ],
    [
        "Китай",
        "China",
        "China",
        "Chine",
        "China",
        "China",
        "Chiny",
        "Çin",
        "中国",
        "中国",
        "الصين",
    ],
    [
        "Япония",
        "Japan",
        "Japan",
        "Japon",
        "Japón",
        "Japão",
        "Japonia",
        "Japonya",
        "日本",
        "日本",
        "اليابان",
    ],
    [
        "Австралия",
        "Australia",
        "Australien",
        "Australie",
        "Australia",
        "Austrália",
        "Australia",
        "Avustralya",
        "澳大利亚",
        "オーストラリア",
        "أستراليا",
    ],
    [
        "Новая Зеландия",
        "New Zealand",
        "Neuseeland",
        "Nouvelle-Zélande",
        "Nueva Zelanda",
        "Nova Zelândia",
        "Nowa Zelandia",
        "Yeni Zelanda",
        "新西兰",
        "ニュージーランド",
        "نيوزيلندا",
    ],
    [
        "Кирибати",
        "Kiribati",
        "Kiribati",
        "Kiribati",
        "Kiribati",
        "Quiribáti",
        "Kiribati",
        "Kiribati",
        "基里巴斯",
        "キリバス",
        "كيريباتي",
    ],
];

#[derive(Clone, Copy, Debug)]
pub struct ZoneCity {
    /// IANA time zone id passed to `chrono-tz`.
    pub id: &'static str,
    /// International city label shown in the list.
    pub city: &'static str,
    pub country: Country,
    /// Extra native names/aliases for search only (never displayed).
    pub keywords: &'static str,
}

impl ZoneCity {
    #[must_use]
    pub fn matches(&self, query_lower: &str, locale: Locale) -> bool {
        if query_lower.is_empty() {
            return true;
        }
        self.city.to_lowercase().contains(query_lower)
            || self
                .country
                .name(locale)
                .to_lowercase()
                .contains(query_lower)
            || self.id.to_lowercase().contains(query_lower)
            || self
                .keywords
                .split_whitespace()
                .any(|word| word.to_lowercase().starts_with(query_lower))
    }
}

/// Curated world cities, roughly west to east so offsets increase down the list.
pub const CITIES: &[ZoneCity] = &[
    ZoneCity {
        id: "Pacific/Honolulu",
        city: "Honolulu",
        country: Country::UnitedStates,
        keywords: "honolulu гонолулу гавайи hawaii ホノルル 檀香山 هونولولو",
    },
    ZoneCity {
        id: "America/Los_Angeles",
        city: "Los Angeles",
        country: Country::UnitedStates,
        keywords: "los angeles лос-анджелес ロサンゼルス 洛杉矶 لوس أنجلوس",
    },
    ZoneCity {
        id: "America/Denver",
        city: "Denver",
        country: Country::UnitedStates,
        keywords: "denver денвер デンバー 丹佛 دنفر",
    },
    ZoneCity {
        id: "America/Mexico_City",
        city: "Mexico City",
        country: Country::Mexico,
        keywords: "mexico city мехико メキシコシティ 墨西哥城 مكسيكو سيتي",
    },
    ZoneCity {
        id: "America/Chicago",
        city: "Chicago",
        country: Country::UnitedStates,
        keywords: "chicago чикаго シカゴ 芝加哥 شيكاغو",
    },
    ZoneCity {
        id: "America/New_York",
        city: "New York",
        country: Country::UnitedStates,
        keywords: "new york нью-йорк ニューヨーク 纽约 نيويورك",
    },
    ZoneCity {
        id: "America/Toronto",
        city: "Toronto",
        country: Country::Canada,
        keywords: "toronto торонто トロント 多伦多 تورونتو",
    },
    ZoneCity {
        id: "America/St_Johns",
        city: "St. John's",
        country: Country::Canada,
        keywords: "st johns сент-джонс ньюфаундленд newfoundland セントジョンズ 圣约翰斯 سانت جونز",
    },
    ZoneCity {
        id: "America/Sao_Paulo",
        city: "São Paulo",
        country: Country::Brazil,
        keywords: "sao paulo сан-паулу サンパウロ 圣保罗 ساو باولو",
    },
    ZoneCity {
        id: "America/Argentina/Buenos_Aires",
        city: "Buenos Aires",
        country: Country::Argentina,
        keywords: "buenos aires буэнос-айрес ブエノスアイレス 布宜诺斯艾利斯 بوينس آيرس",
    },
    ZoneCity {
        id: "Europe/Lisbon",
        city: "Lisbon",
        country: Country::Portugal,
        keywords: "lisbon лиссабон リスボン 里斯本 لشبونة",
    },
    ZoneCity {
        id: "Europe/London",
        city: "London",
        country: Country::UnitedKingdom,
        keywords: "london лондон ロンドン 伦敦 لندن",
    },
    ZoneCity {
        id: "Europe/Paris",
        city: "Paris",
        country: Country::France,
        keywords: "paris париж パリ 巴黎 باريس",
    },
    ZoneCity {
        id: "Europe/Berlin",
        city: "Berlin",
        country: Country::Germany,
        keywords: "berlin берлин ベルリン 柏林 برلين",
    },
    ZoneCity {
        id: "Europe/Madrid",
        city: "Madrid",
        country: Country::Spain,
        keywords: "madrid мадрид マドリード 马德里 مدريد",
    },
    ZoneCity {
        id: "Europe/Warsaw",
        city: "Warsaw",
        country: Country::Poland,
        keywords: "warsaw варшава ワルシャワ 华沙 وارسو",
    },
    ZoneCity {
        id: "Africa/Lagos",
        city: "Lagos",
        country: Country::Nigeria,
        keywords: "lagos лагос ラゴス 拉各斯 لاغوس",
    },
    ZoneCity {
        id: "Africa/Cairo",
        city: "Cairo",
        country: Country::Egypt,
        keywords: "cairo каир カイロ 开罗 القاهرة",
    },
    ZoneCity {
        id: "Africa/Johannesburg",
        city: "Johannesburg",
        country: Country::SouthAfrica,
        keywords: "johannesburg йоханнесбург ヨハネスブルグ 约翰内斯堡 جوهانسبرغ",
    },
    ZoneCity {
        id: "Africa/Nairobi",
        city: "Nairobi",
        country: Country::Kenya,
        keywords: "nairobi найроби ナイロビ 内罗毕 نيروبي",
    },
    ZoneCity {
        id: "Europe/Istanbul",
        city: "Istanbul",
        country: Country::Turkey,
        keywords: "istanbul стамбул イスタンブール 伊斯坦布尔 إسطنبول",
    },
    ZoneCity {
        id: "Europe/Moscow",
        city: "Moscow",
        country: Country::Russia,
        keywords: "moscow москва モスクワ 莫斯科 موسكو",
    },
    ZoneCity {
        id: "Asia/Dubai",
        city: "Dubai",
        country: Country::UnitedArabEmirates,
        keywords: "dubai дубай ドバイ 迪拜 دبي",
    },
    ZoneCity {
        id: "Asia/Kolkata",
        city: "New Delhi",
        country: Country::India,
        keywords: "new delhi нью-дели дели индия mumbai ニューデリー 新德里 نيودلهي",
    },
    ZoneCity {
        id: "Asia/Kathmandu",
        city: "Kathmandu",
        country: Country::Nepal,
        keywords: "kathmandu катманду カトマンズ 加德满都 كاتماندو",
    },
    ZoneCity {
        id: "Asia/Bangkok",
        city: "Bangkok",
        country: Country::Thailand,
        keywords: "bangkok бангкок バンコク 曼谷 بانكوك",
    },
    ZoneCity {
        id: "Asia/Shanghai",
        city: "Shanghai",
        country: Country::China,
        keywords: "shanghai шанхай beijing пекин 北京 上海 シャンハイ شنغهاي",
    },
    ZoneCity {
        id: "Asia/Tokyo",
        city: "Tokyo",
        country: Country::Japan,
        keywords: "tokyo токио 東京 东京 トウキョウ طوكيو",
    },
    ZoneCity {
        id: "Australia/Perth",
        city: "Perth",
        country: Country::Australia,
        keywords: "perth перт パース 珀斯 بيرث",
    },
    ZoneCity {
        id: "Australia/Adelaide",
        city: "Adelaide",
        country: Country::Australia,
        keywords: "adelaide аделаида アデレード 阿德莱德 أديلايد",
    },
    ZoneCity {
        id: "Australia/Sydney",
        city: "Sydney",
        country: Country::Australia,
        keywords: "sydney сидней シドニー 悉尼 سيدني",
    },
    ZoneCity {
        id: "Asia/Vladivostok",
        city: "Vladivostok",
        country: Country::Russia,
        keywords: "vladivostok владивосток ウラジオストク 符拉迪沃斯托克 فلاديفوستوك",
    },
    ZoneCity {
        id: "Pacific/Auckland",
        city: "Auckland",
        country: Country::NewZealand,
        keywords: "auckland окленд オークランド 奥克兰 أوكلاند",
    },
    ZoneCity {
        id: "Pacific/Kiritimati",
        city: "Kiritimati",
        country: Country::Kiribati,
        keywords: "kiritimati киритимати кирибати キリスィマスィ 圣诞岛 كيريتيماسي",
    },
];

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    fn epoch(year: i32, month: u32, day: u32, hour: u32, minute: u32) -> i64 {
        chrono::DateTime::<Utc>::from_naive_utc_and_offset(
            NaiveDate::from_ymd_opt(year, month, day)
                .expect("date")
                .and_hms_opt(hour, minute, 0)
                .expect("time"),
            Utc,
        )
        .timestamp_millis()
    }

    fn civil(year: i32, month: u8, day: u8, hour: u8, minute: u8) -> CivilDateTime {
        CivilDateTime::new(year, month, day, hour, minute, 0, 0).expect("civil")
    }

    #[test]
    fn all_curated_cities_use_valid_iana_zones() {
        let mut ids = BTreeSet::new();
        for entry in CITIES {
            assert!(ids.insert(entry.id), "duplicate zone id: {}", entry.id);
            assert!(
                entry.id.parse::<Tz>().is_ok(),
                "invalid IANA id: {}",
                entry.id
            );
            assert!(!entry.city.is_empty());
            assert!(!entry.keywords.is_empty());
            let zone = ClockZone::from_zone_id(Some(entry.id));
            assert_eq!(zone.zone_id(), Some(entry.id));
        }
        // Broad coverage from UTC-10 to UTC+14 and half/quarter-hour offsets.
        assert!(CITIES.len() >= 30);
        assert!(CITIES.iter().any(|c| c.id == "Pacific/Honolulu"));
        assert!(CITIES.iter().any(|c| c.id == "Pacific/Kiritimati"));
        assert!(CITIES.iter().any(|c| c.id == "Asia/Kolkata"));
        assert!(CITIES.iter().any(|c| c.id == "Asia/Kathmandu"));
    }

    #[test]
    fn country_names_cover_all_languages() {
        for (index, names) in COUNTRY_NAMES.iter().enumerate() {
            for (locale_index, locale) in Locale::ALL.into_iter().enumerate() {
                let name = names[locale_index];
                assert!(
                    !name.trim().is_empty(),
                    "empty country name {index}/{locale:?}"
                );
                assert_eq!(name, names[locale.index()]);
            }
        }
        assert_eq!(Country::Germany.name(Locale::Ru), "Германия");
        assert_eq!(Country::Japan.name(Locale::JaJp), "日本");
        assert_eq!(
            Country::UnitedArabEmirates.name(Locale::Ar),
            "الإمارات العربية المتحدة"
        );
    }

    #[test]
    fn invalid_and_missing_ids_fall_back_to_system() {
        assert!(matches!(ClockZone::from_zone_id(None), ClockZone::System));
        assert!(matches!(
            ClockZone::from_zone_id(Some("")),
            ClockZone::System
        ));
        assert!(matches!(
            ClockZone::from_zone_id(Some("Not/AZone")),
            ClockZone::System
        ));
        let zone = ClockZone::from_zone_id(Some("Europe/Berlin"));
        assert_eq!(zone.zone_id(), Some("Europe/Berlin"));
        assert!(matches!(zone, ClockZone::Iana(chrono_tz::Europe::Berlin)));
    }

    #[test]
    fn berlin_handles_winter_and_summer_time() {
        let zone = ClockZone::from_zone_id(Some("Europe/Berlin"));
        let winter = zone.local(epoch(2026, 1, 15, 12, 0));
        assert_eq!(winter, civil(2026, 1, 15, 13, 0));
        let summer = zone.local(epoch(2026, 7, 15, 12, 0));
        assert_eq!(summer, civil(2026, 7, 15, 14, 0));
        assert_eq!(
            format_utc_offset(&zone, epoch(2026, 1, 15, 12, 0)),
            "UTC+01:00"
        );
        assert_eq!(
            format_utc_offset(&zone, epoch(2026, 7, 15, 12, 0)),
            "UTC+02:00"
        );
    }

    #[test]
    fn berlin_dst_gap_does_not_resolve_and_overlap_picks_first() {
        let zone = ClockZone::from_zone_id(Some("Europe/Berlin"));
        // 2026-03-29 02:30 does not exist in Berlin.
        assert_eq!(zone.resolve(civil(2026, 3, 29, 2, 30)), None);
        // 03:30 CEST is 01:30 UTC.
        assert_eq!(
            zone.resolve(civil(2026, 3, 29, 3, 30)),
            Some(epoch(2026, 3, 29, 1, 30))
        );
        // 2026-10-25 02:30 happens twice; the first (CEST, UTC+2) is 00:30 UTC.
        assert_eq!(
            zone.resolve(civil(2026, 10, 25, 2, 30)),
            Some(epoch(2026, 10, 25, 0, 30))
        );
        // A round trip through the first occurrence stays on the same wall time.
        let resolved = zone.resolve(civil(2026, 10, 25, 2, 30)).expect("first");
        assert_eq!(zone.local(resolved), civil(2026, 10, 25, 2, 30));
    }

    #[test]
    fn half_and_quarter_hour_offsets_format_correctly() {
        let india = ClockZone::from_zone_id(Some("Asia/Kolkata"));
        assert_eq!(
            format_utc_offset(&india, epoch(2026, 6, 1, 0, 0)),
            "UTC+05:30"
        );
        let nepal = ClockZone::from_zone_id(Some("Asia/Kathmandu"));
        assert_eq!(
            format_utc_offset(&nepal, epoch(2026, 6, 1, 0, 0)),
            "UTC+05:45"
        );
        let newfoundland = ClockZone::from_zone_id(Some("America/St_Johns"));
        assert_eq!(
            format_utc_offset(&newfoundland, epoch(2026, 1, 15, 12, 0)),
            "UTC-03:30"
        );
        let kiritimati = ClockZone::from_zone_id(Some("Pacific/Kiritimati"));
        assert_eq!(
            format_utc_offset(&kiritimati, epoch(2026, 6, 1, 0, 0)),
            "UTC+14:00"
        );
    }

    #[test]
    fn search_matches_city_country_id_and_native_aliases() {
        let tokyo = CITIES.iter().find(|c| c.city == "Tokyo").expect("Tokyo");
        assert!(tokyo.matches("tok", Locale::En));
        assert!(tokyo.matches("токио", Locale::Ru));
        assert!(tokyo.matches("東京", Locale::JaJp));
        assert!(tokyo.matches("япон", Locale::Ru));
        assert!(tokyo.matches("japan", Locale::En));
        assert!(tokyo.matches("asia/tokyo", Locale::En));
        assert!(tokyo.matches("japón", Locale::Es));
        assert!(!tokyo.matches("berlin", Locale::De));
        let berlin = CITIES.iter().find(|c| c.city == "Berlin").expect("Berlin");
        assert!(berlin.matches("герман", Locale::Ru));
        assert!(berlin.matches("deutschland", Locale::De));
        assert!(berlin.matches("berlin", Locale::Ar));
        // Native aliases are matched by word prefix, not arbitrary substring.
        let vladivostok = CITIES
            .iter()
            .find(|c| c.city == "Vladivostok")
            .expect("Vladivostok");
        assert!(vladivostok.matches("vlad", Locale::En));
        assert!(vladivostok.matches("влад", Locale::Ru));
        assert!(vladivostok.matches("vladivos", Locale::En));
    }

    #[test]
    fn timezone_ids_are_stable_and_distinct() {
        let ids: BTreeSet<&str> = CITIES.iter().map(|c| c.id).collect();
        assert_eq!(ids.len(), CITIES.len());
        assert_eq!(CITIES.len(), 34);
    }
}
