//! Settings: cited constants that the user can change (`spec/settings.md`).

use crate::config::{ConfigError, ConfigErrorKind};
use crate::uncertain::Measured;

const CITATION_CODATA: &str = "CODATA 2022 (Mohr, Newell, Taylor, Tiesinga 2024), arXiv:2409.03787, Table XXXII; read: direct";

/// The physical constants, in SI units. Each constant is finite and above 0.
///
/// ```
/// use ricemath_geotech::settings::Constants;
/// assert_eq!(Constants::CODATA2022.speed_of_light.value(), 299_792_458.0);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Constants {
    /// Newtonian constant of gravitation, m^3 kg^-1 s^-2.
    pub gravitational_constant: Measured<f64>,
    /// Speed of light in vacuum, m s^-1.
    pub speed_of_light: Measured<f64>,
    /// Planck constant, J s.
    pub planck_constant: Measured<f64>,
    /// Boltzmann constant, J K^-1.
    pub boltzmann_constant: Measured<f64>,
    /// Elementary charge, C.
    pub elementary_charge: Measured<f64>,
    /// Stefan-Boltzmann constant, W m^-2 K^-4.
    pub stefan_boltzmann_constant: Measured<f64>,
    /// The key of the set.
    pub key: &'static str,
    /// The citation of the set.
    pub citation: &'static str,
}

impl Constants {
    /// The CODATA 2022 recommended values (the rows of `spec/constants.tsv`).
    ///
    /// ```
    /// use ricemath_geotech::settings::Constants;
    /// assert_eq!(Constants::CODATA2022.key, "codata2022");
    /// ```
    pub const CODATA2022: Self = Self {
        gravitational_constant: Measured::new_unchecked(6.67430e-11, 0.00015e-11),
        speed_of_light: Measured::exact(299_792_458.0),
        planck_constant: Measured::exact(6.626_070_15e-34),
        boltzmann_constant: Measured::exact(1.380_649e-23),
        elementary_charge: Measured::exact(1.602_176_634e-19),
        stefan_boltzmann_constant: Measured::exact(5.670_374_419_184_429_4e-08),
        key: "codata2022",
        citation: CITATION_CODATA,
    };

    /// The keys of the named sets.
    ///
    /// ```
    /// use ricemath_geotech::settings::Constants;
    /// assert_eq!(Constants::KEYS, &["codata2022"]);
    /// ```
    pub const KEYS: &'static [&'static str] = &["codata2022"];

    /// Find a named set.
    ///
    /// ```
    /// use ricemath_geotech::settings::Constants;
    /// assert!(Constants::by_key("codata2022").is_some());
    /// assert!(Constants::by_key("nope").is_none());
    /// ```
    #[must_use]
    pub fn by_key(key: &str) -> Option<Self> {
        match key {
            "codata2022" => Some(Self::CODATA2022),
            _ => None,
        }
    }
}

/// The settings of the library.
///
/// ```
/// use ricemath_geotech::settings::Settings;
/// let mut s = Settings::DEFAULT;
/// s.constants.speed_of_light = ricemath_geotech::uncertain::Measured::exact(3.0e8);
/// assert_ne!(s, Settings::DEFAULT);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settings {
    /// The physical constants.
    pub constants: Constants,
    /// Unit weight of water, N/m^3: 1000 kg/m^3 times standard gravity (exact by choice). Above 0.
    pub unit_weight_water: Measured<f64>,
}

impl Default for Settings {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// The description of one setting (a line of `spec/settings.tsv`).
///
/// ```
/// use ricemath_geotech::settings::Settings;
/// assert_eq!(Settings::info()[0].key, "constants");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingInfo {
    /// The key.
    pub key: &'static str,
    /// The unit, or `-`.
    pub unit: &'static str,
    /// The citation, or the data file of the default.
    pub citation: &'static str,
    /// The locator in the citation, or `-`.
    pub locator: &'static str,
    /// True when the default has no standard deviation.
    pub exact: bool,
    /// What the setting is.
    pub text: &'static str,
}

const CITATION_WATER: &str = "Choice of this library: 1000 kg/m^3 times standard gravity 9.80665 m/s^2 (CGPM 1901); read: none";

static INFO: [SettingInfo; 2] = [
    SettingInfo {
        key: "constants",
        unit: "-",
        citation: "spec/constants.tsv",
        locator: "-",
        exact: false,
        text: "The physical constants. Each constant is finite and above 0.",
    },
    SettingInfo {
        key: "unit_weight_water",
        unit: "N/m^3",
        citation: CITATION_WATER,
        locator: "-",
        exact: true,
        text: "Unit weight of water: 1000 kg/m^3 times standard gravity, exact by choice. Above 0.",
    },
];

/// A numeric key: one entry of the table of numbers. A later task adds a setting with one entry.
pub(crate) struct NumKey {
    pub(crate) key: &'static str,
    pub(crate) get: fn(&Settings) -> Measured<f64>,
    pub(crate) put: fn(&mut Settings, Measured<f64>),
    pub(crate) citation: fn(&Settings) -> &'static str,
    /// Lowest value; `lo_open` says the value must be above it, not equal.
    pub(crate) lo: f64,
    pub(crate) lo_open: bool,
    pub(crate) hi: f64,
}

impl NumKey {
    pub(crate) fn in_range(&self, v: f64) -> bool {
        v.is_finite()
            && (if self.lo_open {
                v > self.lo
            } else {
                v >= self.lo
            })
            && v <= self.hi
    }
}

/// A key that selects a named set. A later task adds a set field with one entry.
pub(crate) struct SetKey {
    pub(crate) key: &'static str,
    pub(crate) sets: &'static [&'static str],
    pub(crate) select: fn(&mut Settings, &str) -> bool,
    pub(crate) current: fn(&Settings) -> &'static str,
}

macro_rules! constant {
    ($name:ident) => {
        NumKey {
            key: concat!("constants.", stringify!($name)),
            get: |s| s.constants.$name,
            put: |s, v| s.constants.$name = v,
            citation: |s| s.constants.citation,
            lo: 0.0,
            lo_open: true,
            hi: f64::INFINITY,
        }
    };
}

pub(crate) static NUMS: [NumKey; 7] = [
    NumKey {
        key: "unit_weight_water",
        get: |s| s.unit_weight_water,
        put: |s, v| s.unit_weight_water = v,
        citation: |_| CITATION_WATER,
        lo: 0.0,
        lo_open: true,
        hi: f64::INFINITY,
    },
    constant!(gravitational_constant),
    constant!(speed_of_light),
    constant!(planck_constant),
    constant!(boltzmann_constant),
    constant!(elementary_charge),
    constant!(stefan_boltzmann_constant),
];

pub(crate) static SETS: [SetKey; 1] = [SetKey {
    key: "constants",
    sets: Constants::KEYS,
    select: |s, k| match Constants::by_key(k) {
        Some(c) => {
            s.constants = c;
            true
        }
        None => false,
    },
    current: |s| s.constants.key,
}];

// The parser of config text keeps one flag for each entry in a fixed array.
pub(crate) const MAX_ENTRIES: usize = 64;
const _: () = assert!(NUMS.len() <= MAX_ENTRIES && SETS.len() <= MAX_ENTRIES);

/// What a key names.
#[derive(Clone, Copy)]
pub(crate) enum Resolved {
    Num { index: usize, sd: bool },
    Set { index: usize },
}

pub(crate) fn resolve(key: &str) -> Option<Resolved> {
    if let Some(index) = SETS.iter().position(|s| s.key == key) {
        return Some(Resolved::Set { index });
    }
    if let Some(index) = NUMS.iter().position(|n| n.key == key) {
        return Some(Resolved::Num { index, sd: false });
    }
    let base = key.strip_suffix("_sd")?;
    let index = NUMS.iter().position(|n| n.key == base)?;
    Some(Resolved::Num { index, sd: true })
}

fn err(kind: ConfigErrorKind) -> ConfigError {
    ConfigError {
        kind,
        line: 0,
        start: 0,
        end: 0,
    }
}

impl Settings {
    /// The defaults.
    ///
    /// ```
    /// use ricemath_geotech::settings::Settings;
    /// assert_eq!(Settings::DEFAULT.constants.key, "codata2022");
    /// ```
    pub const DEFAULT: Self = Self {
        constants: Constants::CODATA2022,
        unit_weight_water: Measured::exact(9806.65),
    };

    /// One entry for each numeric field and each set field, in the order of `spec/settings.tsv`.
    ///
    /// ```
    /// use ricemath_geotech::settings::Settings;
    /// assert!(!Settings::info().is_empty());
    /// ```
    #[must_use]
    pub fn info() -> &'static [SettingInfo] {
        &INFO
    }

    /// Read a number by key. The key `name_sd` gives the standard deviation of `name` as the value.
    ///
    /// ```
    /// use ricemath_geotech::settings::Settings;
    /// let c = Settings::DEFAULT.get("constants.speed_of_light").unwrap();
    /// assert_eq!(c.value(), 299_792_458.0);
    /// ```
    #[must_use]
    pub fn get(&self, key: &str) -> Option<Measured<f64>> {
        match resolve(key)? {
            Resolved::Num { index, sd: false } => Some((NUMS[index].get)(self)),
            Resolved::Num { index, sd: true } => {
                Some(Measured::exact((NUMS[index].get)(self).std_dev()))
            }
            Resolved::Set { .. } => None,
        }
    }

    /// Set a number by key. With the key `name_sd` the value of `value` is the new standard deviation.
    ///
    /// # Errors
    /// `UnknownKey`, `OutOfRange` or `NegativeStdDev`; nothing changes on an error.
    ///
    /// ```
    /// use ricemath_geotech::{settings::Settings, uncertain::Measured};
    /// let mut s = Settings::DEFAULT;
    /// s.set("constants.speed_of_light", Measured::exact(3.0e8)).unwrap();
    /// assert!(s.set("constants.speed_of_light", Measured::exact(-1.0)).is_err());
    /// ```
    pub fn set(&mut self, key: &str, value: Measured<f64>) -> Result<(), ConfigError> {
        match resolve(key).ok_or(err(ConfigErrorKind::UnknownKey))? {
            Resolved::Num { index, sd: false } => {
                let n = &NUMS[index];
                if !n.in_range(value.value()) {
                    return Err(err(ConfigErrorKind::OutOfRange));
                }
                (n.put)(self, value);
                Ok(())
            }
            Resolved::Num { index, sd: true } => {
                let n = &NUMS[index];
                let s = value.value();
                if s.is_nan() || s < 0.0 {
                    return Err(err(ConfigErrorKind::NegativeStdDev));
                }
                if s.is_infinite() {
                    return Err(err(ConfigErrorKind::OutOfRange));
                }
                let cur = (n.get)(self);
                (n.put)(self, Measured::new_unchecked(cur.value(), s));
                Ok(())
            }
            Resolved::Set { .. } => Err(err(ConfigErrorKind::BadNumber)),
        }
    }

    /// Set a number to the fraction `num/den`, with a standard deviation of 0.
    ///
    /// # Errors
    /// `BadNumber` for a fraction that `exact::fraction` refuses; otherwise the errors of [`Settings::set`].
    ///
    /// ```
    /// use ricemath_geotech::settings::Settings;
    /// let mut s = Settings::DEFAULT;
    /// s.set_fraction("constants.gravitational_constant", 1, 3).unwrap();
    /// assert_eq!(s.get("constants.gravitational_constant").unwrap().value(), 1.0 / 3.0);
    /// assert!(s.set_fraction("constants.speed_of_light", 1, 0).is_err());
    /// ```
    pub fn set_fraction(&mut self, key: &str, num: i64, den: i64) -> Result<(), ConfigError> {
        let v = crate::exact::fraction(num, den).ok_or(err(ConfigErrorKind::BadNumber))?;
        self.set(key, Measured::exact(v))
    }

    /// Select a named set for a set field.
    ///
    /// # Errors
    /// `UnknownKey` for a key that is not a set field, `UnknownSet` for a set that is not a set of that field.
    ///
    /// ```
    /// use ricemath_geotech::settings::Settings;
    /// let mut s = Settings::DEFAULT;
    /// s.set_named("constants", "codata2022").unwrap();
    /// assert!(s.set_named("constants", "nope").is_err());
    /// ```
    pub fn set_named(&mut self, key: &str, set_key: &str) -> Result<(), ConfigError> {
        match resolve(key) {
            Some(Resolved::Set { index }) => {
                if (SETS[index].select)(self, set_key) {
                    Ok(())
                } else {
                    Err(err(ConfigErrorKind::UnknownSet))
                }
            }
            _ => Err(err(ConfigErrorKind::UnknownKey)),
        }
    }

    /// Check that each value is finite and in its range.
    ///
    /// # Errors
    /// `OutOfRange` for a value, `NegativeStdDev` for a standard deviation.
    ///
    /// ```
    /// use ricemath_geotech::settings::Settings;
    /// assert!(Settings::DEFAULT.validate().is_ok());
    /// ```
    pub fn validate(&self) -> Result<(), ConfigError> {
        for n in &NUMS {
            let m = (n.get)(self);
            if !n.in_range(m.value()) {
                return Err(err(ConfigErrorKind::OutOfRange));
            }
            let s = m.std_dev();
            if s.is_nan() || s < 0.0 {
                return Err(err(ConfigErrorKind::NegativeStdDev));
            }
            if s.is_infinite() {
                return Err(err(ConfigErrorKind::OutOfRange));
            }
        }
        Ok(())
    }
}

/// One coefficient of a named set of any kind.
///
/// ```
/// use ricemath_geotech::settings::named_set_value;
/// let c = named_set_value("codata2022", "speed_of_light").unwrap();
/// assert_eq!(c.value(), 299_792_458.0);
/// ```
#[must_use]
pub fn named_set_value(set_key: &str, coefficient: &str) -> Option<Measured<f64>> {
    for field in &SETS {
        if !field.sets.contains(&set_key) {
            continue;
        }
        let mut s = Settings::DEFAULT;
        if !(field.select)(&mut s, set_key) {
            continue;
        }
        for n in &NUMS {
            let rest = n
                .key
                .strip_prefix(field.key)
                .and_then(|r| r.strip_prefix('.'));
            if rest == Some(coefficient) {
                return Some((n.get)(&s));
            }
        }
    }
    None
}
