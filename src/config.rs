//! Config text: the `.yml` form and the `.env` form (`spec/settings.md` sections 3 and 4).
//!
//! One scanner for each form gives lines of `key = value`; one function applies them using the table of keys in
//! the module `settings`. Nothing here allocates memory.

use crate::settings::{MAX_ENTRIES, NUMS, Resolved, SETS, Settings, resolve};
use crate::uncertain::Measured;
use core::fmt::{self, Write};

/// The section name in a `.yml` file.
const SECTION: &str = "geotech";
/// The start of the name of an environment variable.
const PREFIX: &str = "RICEMATH_GEOTECH_";
const KEY_BUFFER: usize = 96;

/// The kind of a config error.
///
/// ```
/// use ricemath_geotech::config::ConfigErrorKind;
/// assert_eq!(ConfigErrorKind::UnknownKey, ConfigErrorKind::UnknownKey);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ConfigErrorKind {
    /// The key is not a setting of this library.
    UnknownKey,
    /// The name is not a named set of that field.
    UnknownSet,
    /// The text is not a finite number.
    BadNumber,
    /// The number is outside the range of the setting.
    OutOfRange,
    /// A standard deviation is negative.
    NegativeStdDev,
    /// The line is not in the accepted form.
    BadSyntax,
    /// A block is deeper than two levels below the section.
    TooDeep,
    /// A key occurs two times.
    DuplicateKey,
    /// The section occurs two times.
    DuplicateSection,
    /// Correct YAML that is outside the accepted subset.
    NotSupported,
}

impl ConfigErrorKind {
    fn text(self) -> &'static str {
        match self {
            Self::UnknownKey => "unknown key",
            Self::UnknownSet => "unknown set name",
            Self::BadNumber => "not a finite number",
            Self::OutOfRange => "value outside its range",
            Self::NegativeStdDev => "negative standard deviation",
            Self::BadSyntax => "bad syntax",
            Self::TooDeep => "block is too deep",
            Self::DuplicateKey => "duplicate key",
            Self::DuplicateSection => "duplicate section",
            Self::NotSupported => "not supported by this parser",
        }
    }
}

/// An error of config text, with the line and the byte range of the text that is wrong.
///
/// ```
/// use ricemath_geotech::settings::Settings;
/// let e = Settings::from_yaml("geotech:\n  constants.gravity: 1\n").unwrap_err();
/// assert_eq!(e.line, 2);
/// assert_eq!(e.to_string(), "line 2: unknown key");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfigError {
    /// The kind of the error.
    pub kind: ConfigErrorKind,
    /// The line number (the first line is 1; 0 for a call of `set`).
    pub line: u32,
    /// The start of the wrong text, in bytes.
    pub start: u32,
    /// The end of the wrong text, in bytes.
    pub end: u32,
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.kind.text())
    }
}

#[cfg(feature = "std")]
impl core::error::Error for ConfigError {}

/// One `key = value` pair of the text. `key` is the full key; the spans are byte ranges in the text.
struct Item<'a> {
    key: &'a str,
    value: &'a str,
    line: u32,
    key_span: (u32, u32),
    value_span: (u32, u32),
}

type Sink<'s> = &'s mut dyn FnMut(&Item<'_>) -> Result<(), ConfigError>;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Form {
    Yaml,
    Env,
}

fn to_u32(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

fn span_of(text: &str, part: &str) -> (u32, u32) {
    let start = part.as_ptr().addr().saturating_sub(text.as_ptr().addr());
    (to_u32(start), to_u32(start + part.len()))
}

fn fail(kind: ConfigErrorKind, line: u32, span: (u32, u32)) -> ConfigError {
    ConfigError {
        kind,
        line,
        start: span.0,
        end: span.1,
    }
}

// ---------------------------------------------------------------- the parts of a key

/// Join `parent` and `child` with a dot into `buf`.
fn join<'b>(buf: &'b mut [u8; KEY_BUFFER], parent: &str, child: &str) -> Option<&'b str> {
    let n = parent.len().checked_add(1)?.checked_add(child.len())?;
    let target = buf.get_mut(..n)?;
    let (parent_out, rest) = target.split_at_mut(parent.len());
    parent_out.copy_from_slice(parent.as_bytes());
    let (dot, child_out) = rest.split_first_mut()?;
    *dot = b'.';
    child_out.copy_from_slice(child.as_bytes());
    core::str::from_utf8(buf.get(..n)?).ok()
}

/// The key of an environment name: lower case, and two underscores make a dot.
fn env_key<'b>(buf: &'b mut [u8; KEY_BUFFER], name_rest: &str) -> Option<&'b str> {
    let mut bytes = name_rest.bytes().peekable();
    let mut output = buf.iter_mut();
    let mut n = 0;
    while let Some(byte) = bytes.next() {
        let out = output.next()?;
        if byte == b'_' && bytes.peek() == Some(&b'_') {
            bytes.next();
            *out = b'.';
        } else {
            *out = byte.to_ascii_lowercase();
        }
        n += 1;
    }
    core::str::from_utf8(buf.get(..n)?).ok()
}

// ---------------------------------------------------------------- the scanner of the .yml form

/// Cut a comment: a `#` at the start or after a space or tab, outside quotes. Trailing space is removed.
fn strip_comment(s: &str) -> &str {
    let mut quote = 0u8;
    let mut prev_space = true;
    for (i, b) in s.bytes().enumerate() {
        if quote != 0 {
            if b == quote {
                quote = 0;
            }
        } else if (b == b'"' || b == b'\'') && prev_space_or_colon(s, i) {
            quote = b;
        } else if b == b'#' && prev_space {
            return s.get(..i).unwrap_or(s).trim_end();
        }
        prev_space = b == b' ' || b == b'\t';
    }
    s.trim_end()
}

fn prev_space_or_colon(s: &str, i: usize) -> bool {
    i == 0 || matches!(s.as_bytes().get(i - 1), Some(b' ' | b'\t' | b':'))
}

/// The key and the rest of a `key: value` line (`content` has no comment and no indentation).
fn split_pair(content: &str) -> Option<(&str, &str)> {
    let bytes = content.as_bytes();
    for (i, &byte) in bytes.iter().enumerate() {
        if byte == b':' && bytes.get(i + 1).is_none_or(|b| matches!(b, b' ' | b'\t')) {
            let key = content.get(..i)?.trim_end();
            if key.is_empty() {
                return None;
            }
            return Some((key, content.get(i + 1..)?.trim_start()));
        }
    }
    None
}

/// The text of a value: unquoted, or the inside of quotes. `None` is bad syntax.
fn unquote(rest: &str) -> Option<&str> {
    let first = rest.as_bytes().first().copied();
    match first {
        Some(q @ (b'"' | b'\'')) => {
            let inner = rest.get(1..)?;
            let end = inner.find(q as char)?;
            if inner.get(end + 1..)?.trim().is_empty() {
                inner.get(..end)
            } else {
                None
            }
        }
        _ => Some(rest.trim_end()),
    }
}

fn is_flow_or_marker(rest: &str) -> bool {
    matches!(
        rest.as_bytes().first(),
        Some(b'[' | b'{' | b'&' | b'*' | b'!' | b'|' | b'>')
    ) || rest.starts_with("- ")
}

struct Pending<'a> {
    key: &'a str,
    line: u32,
    has_child: bool,
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum Where {
    Nowhere,
    Ours,
    Other,
}

struct YamlState<'a> {
    place: Where,
    seen_section: bool,
    seen_content: bool,
    i1: Option<usize>,
    i2: Option<usize>,
    parent: Option<Pending<'a>>,
    empty2: Option<(&'a str, u32)>,
}

impl<'a> YamlState<'a> {
    fn section(&mut self, text: &str, content: &'a str, line_no: u32) -> Result<(), ConfigError> {
        if content == "---" && !self.seen_content {
            self.seen_content = true;
            return Ok(());
        }
        self.seen_content = true;
        if self.place == Where::Ours {
            self.flush(text)?;
        }
        let Some((name, rest)) = split_pair(content) else {
            if content.starts_with("- ") || content == "-" {
                self.place = Where::Other;
                return Ok(());
            }
            if self.place == Where::Other {
                return Ok(());
            }
            return Err(fail(
                ConfigErrorKind::BadSyntax,
                line_no,
                span_of(text, content),
            ));
        };
        if name != SECTION {
            self.place = Where::Other;
            return Ok(());
        }
        if self.seen_section {
            return Err(fail(
                ConfigErrorKind::DuplicateSection,
                line_no,
                span_of(text, name),
            ));
        }
        self.seen_section = true;
        self.place = Where::Ours;
        self.i1 = None;
        self.i2 = None;
        if !rest.is_empty() {
            let kind = if is_flow_or_marker(rest) {
                ConfigErrorKind::NotSupported
            } else {
                ConfigErrorKind::BadSyntax
            };
            return Err(fail(kind, line_no, span_of(text, rest)));
        }
        Ok(())
    }

    fn level(
        &mut self,
        text: &str,
        indent: usize,
        line_no: u32,
        key_span: (u32, u32),
    ) -> Result<bool, ConfigError> {
        let i1 = *self.i1.get_or_insert(indent);
        let level2 = if indent == i1 {
            false
        } else if indent < i1 || self.parent.is_none() {
            return Err(fail(ConfigErrorKind::BadSyntax, line_no, key_span));
        } else {
            let i2 = *self.i2.get_or_insert(indent);
            if indent > i2 {
                return Err(fail(ConfigErrorKind::TooDeep, line_no, key_span));
            }
            if indent < i2 {
                return Err(fail(ConfigErrorKind::BadSyntax, line_no, key_span));
            }
            if let Some((k, l)) = self.empty2.take() {
                return Err(fail(ConfigErrorKind::BadSyntax, l, span_of(text, k)));
            }
            true
        };
        Ok(level2)
    }

    fn item(
        &mut self,
        text: &str,
        key: &'a str,
        rest: &'a str,
        level2: bool,
        line_no: u32,
        sink: Sink<'_>,
    ) -> Result<(), ConfigError> {
        let key_span = span_of(text, key);
        if rest.is_empty() {
            // A header of a block (level 1), or a `set:` line without value (level 2: bad syntax at the next line).
            if level2 {
                self.empty2 = Some((key, line_no));
                if let Some(p) = self.parent.as_mut() {
                    p.has_child = true;
                }
                return Ok(());
            }
            self.flush(text)?;
            self.parent = Some(Pending {
                key,
                line: line_no,
                has_child: false,
            });
            return Ok(());
        }
        if is_flow_or_marker(rest) {
            return Err(fail(
                ConfigErrorKind::NotSupported,
                line_no,
                span_of(text, rest),
            ));
        }
        let Some(value) = unquote(rest) else {
            return Err(fail(
                ConfigErrorKind::BadSyntax,
                line_no,
                span_of(text, rest),
            ));
        };
        let value_span = span_of(text, value);
        if level2 {
            let Some(p) = self.parent.as_mut() else {
                return Ok(());
            };
            p.has_child = true;
            let parent = p.key;
            let mut buf = [0u8; KEY_BUFFER];
            let full = if key == "set" {
                Some(parent)
            } else {
                join(&mut buf, parent, key)
            };
            let Some(full) = full else {
                return Err(fail(ConfigErrorKind::UnknownKey, line_no, key_span));
            };
            sink(&Item {
                key: full,
                value,
                line: line_no,
                key_span,
                value_span,
            })?;
        } else {
            self.flush(text)?;
            sink(&Item {
                key,
                value,
                line: line_no,
                key_span,
                value_span,
            })?;
        }
        Ok(())
    }

    /// A block header without lines below it, or a `set:` line without a value, is bad syntax.
    fn flush(&mut self, text: &str) -> Result<(), ConfigError> {
        if let Some(p) = self.parent.take() {
            if !p.has_child {
                return Err(fail(
                    ConfigErrorKind::BadSyntax,
                    p.line,
                    span_of(text, p.key),
                ));
            }
        }
        if let Some((k, line)) = self.empty2.take() {
            return Err(fail(ConfigErrorKind::BadSyntax, line, span_of(text, k)));
        }
        Ok(())
    }
}

fn scan_yaml(text: &str, sink: Sink<'_>) -> Result<(), ConfigError> {
    let mut st = YamlState {
        place: Where::Nowhere,
        seen_section: false,
        seen_content: false,
        i1: None,
        i2: None,
        parent: None,
        empty2: None,
    };
    for (n, raw) in text.split('\n').enumerate() {
        let line_no = to_u32(n + 1);
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        let body = line.trim_start_matches([' ', '\t']);
        let lead = line.len() - body.len();
        let content = strip_comment(body);
        if content.is_empty() {
            continue;
        }
        let indent = lead;
        if indent == 0 {
            st.section(text, content, line_no)?;
            continue;
        }
        match st.place {
            Where::Other => continue,
            Where::Nowhere => {
                return Err(fail(
                    ConfigErrorKind::BadSyntax,
                    line_no,
                    span_of(text, content),
                ));
            }
            Where::Ours => {}
        }
        if line.get(..lead).is_some_and(|prefix| prefix.contains('\t')) {
            return Err(fail(
                ConfigErrorKind::BadSyntax,
                line_no,
                span_of(text, line.get(..lead).unwrap_or(line)),
            ));
        }
        if content == "-" || content.starts_with("- ") {
            return Err(fail(
                ConfigErrorKind::NotSupported,
                line_no,
                span_of(text, content),
            ));
        }
        let Some((key, rest)) = split_pair(content) else {
            return Err(fail(
                ConfigErrorKind::BadSyntax,
                line_no,
                span_of(text, content),
            ));
        };
        let key_span = span_of(text, key);
        // The level of the line.
        let level2 = st.level(text, indent, line_no, key_span)?;
        st.item(text, key, rest, level2, line_no, sink)?;
    }
    if st.place == Where::Ours {
        st.flush(text)?;
    }
    Ok(())
}

// ---------------------------------------------------------------- the scanner of the .env form

fn scan_env(text: &str, sink: Sink<'_>) -> Result<(), ConfigError> {
    for (n, raw) in text.split('\n').enumerate() {
        let line_no = to_u32(n + 1);
        let mut line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(r) = line.strip_prefix("export ") {
            line = r.trim_start();
        }
        let (name, value) = match line.split_once('=') {
            Some((a, b)) => (a.trim_end(), b.trim()),
            None => (line, ""),
        };
        let Some(rest) = name.strip_prefix(PREFIX) else {
            continue;
        };
        if !line.contains('=') {
            return Err(fail(
                ConfigErrorKind::BadSyntax,
                line_no,
                span_of(text, name),
            ));
        }
        let value = match value.as_bytes() {
            [q @ (b'"' | b'\''), .., last] if q == last => {
                value.get(1..value.len() - 1).unwrap_or(value)
            }
            _ => value,
        };
        let mut buf = [0u8; KEY_BUFFER];
        let key_span = span_of(text, name);
        let Some(key) = env_key(&mut buf, rest) else {
            return Err(fail(ConfigErrorKind::UnknownKey, line_no, key_span));
        };
        sink(&Item {
            key,
            value,
            line: line_no,
            key_span,
            value_span: span_of(text, value),
        })?;
    }
    Ok(())
}

// ---------------------------------------------------------------- applying the items

enum Parsed<'a> {
    Select(usize, &'a str),
    Value(usize, f64),
    StdDev(usize, f64),
}

/// The one reader of a number in config text, for the `.yml` form and the `.env` form: a decimal text or a
/// fraction `p/q` (section 4 of `spec/exact.md`). Each other text with a `/` is not a number.
fn parse_number(s: &str) -> Option<f64> {
    if s.contains('/') {
        return crate::exact::parse_fraction(s);
    }
    s.parse::<f64>().ok().filter(|v| v.is_finite())
}

fn parse_item<'a>(item: &Item<'a>) -> Result<Parsed<'a>, ConfigError> {
    let Some(resolved) = resolve(item.key) else {
        return Err(fail(ConfigErrorKind::UnknownKey, item.line, item.key_span));
    };
    let bad_number = fail(ConfigErrorKind::BadNumber, item.line, item.value_span);
    match resolved {
        Resolved::Set { index } => {
            if SETS
                .get(index)
                .ok_or_else(|| fail(ConfigErrorKind::UnknownKey, item.line, item.key_span))?
                .sets
                .contains(&item.value)
            {
                Ok(Parsed::Select(index, item.value))
            } else {
                Err(fail(
                    ConfigErrorKind::UnknownSet,
                    item.line,
                    item.value_span,
                ))
            }
        }
        Resolved::Num { index, sd: false } => {
            let v = parse_number(item.value).ok_or(bad_number)?;
            if NUMS
                .get(index)
                .ok_or_else(|| fail(ConfigErrorKind::UnknownKey, item.line, item.key_span))?
                .in_range(v)
            {
                Ok(Parsed::Value(index, v))
            } else {
                Err(fail(
                    ConfigErrorKind::OutOfRange,
                    item.line,
                    item.value_span,
                ))
            }
        }
        Resolved::Num { index, sd: true } => {
            let v = parse_number(item.value).ok_or(bad_number)?;
            if v < 0.0 {
                Err(fail(
                    ConfigErrorKind::NegativeStdDev,
                    item.line,
                    item.value_span,
                ))
            } else {
                Ok(Parsed::StdDev(index, v))
            }
        }
    }
}

fn apply_parsed(s: &mut Settings, p: &Parsed<'_>) -> Result<(), ConfigError> {
    let unknown = fail(ConfigErrorKind::UnknownKey, 0, (0, 0));
    match *p {
        Parsed::Select(index, name) => {
            let _ = (SETS.get(index).ok_or(unknown)?.select)(s, name);
        }
        Parsed::Value(index, v) => (NUMS.get(index).ok_or(unknown)?.put)(s, Measured::exact(v)),
        Parsed::StdDev(index, sd) => {
            let cur = (NUMS.get(index).ok_or(unknown)?.get)(s);
            (NUMS.get(index).ok_or(unknown)?.put)(s, Measured::new_unchecked(cur.value(), sd));
        }
    }
    Ok(())
}

fn seen_index(p: &Parsed<'_>) -> usize {
    match *p {
        Parsed::Value(i, _) => i,
        Parsed::StdDev(i, _) => MAX_ENTRIES + i,
        Parsed::Select(i, _) => 2 * MAX_ENTRIES + i,
    }
}

fn phase_of(p: &Parsed<'_>) -> u8 {
    match p {
        Parsed::Select(..) => 1,
        Parsed::Value(..) => 2,
        Parsed::StdDev(..) => 3,
    }
}

fn run(settings: &mut Settings, form: Form, text: &str) -> Result<usize, ConfigError> {
    let scan = if form == Form::Yaml {
        scan_yaml
    } else {
        scan_env
    };
    // Phase 0 checks every line in the order of the text. Phases 1 to 3 apply: sets, values, standard deviations.
    let mut count = 0;
    let mut seen = [false; 3 * MAX_ENTRIES];
    scan(text, &mut |item| {
        let p = parse_item(item)?;
        if form == Form::Yaml {
            let slot = seen
                .get_mut(seen_index(&p))
                .ok_or_else(|| fail(ConfigErrorKind::UnknownKey, item.line, item.key_span))?;
            if *slot {
                return Err(fail(
                    ConfigErrorKind::DuplicateKey,
                    item.line,
                    item.key_span,
                ));
            }
            *slot = true;
        }
        count += 1;
        Ok(())
    })?;
    let mut work = *settings;
    for phase in 1..=3u8 {
        scan(text, &mut |item| {
            let p = parse_item(item)?;
            if phase_of(&p) == phase {
                apply_parsed(&mut work, &p)?;
            }
            Ok(())
        })?;
    }
    *settings = work;
    Ok(count)
}

impl Settings {
    /// Apply the section `geotech` of the text of a `.yml` file. Gives the number of `key: value` lines applied.
    /// Nothing changes when it gives an error. See `spec/settings.md` section 3.1.
    ///
    /// # Errors
    /// A [`ConfigError`] with the line and byte range of the wrong text.
    ///
    /// ```
    /// use ricemath_geotech::settings::Settings;
    /// let mut s = Settings::DEFAULT;
    /// let n = s.apply_yaml("geotech:\n  constants.speed_of_light: 3e8\n").unwrap();
    /// assert_eq!(n, 1);
    /// assert_eq!(s.get("constants.speed_of_light").unwrap().value(), 3e8);
    /// ```
    pub fn apply_yaml(&mut self, text: &str) -> Result<usize, ConfigError> {
        run(self, Form::Yaml, text)
    }

    /// Apply the lines `RICEMATH_GEOTECH_*` of the text of a `.env` file. Gives the number of lines applied.
    ///
    /// # Errors
    /// A [`ConfigError`] with the line and byte range of the wrong text.
    ///
    /// ```
    /// use ricemath_geotech::settings::Settings;
    /// let mut s = Settings::DEFAULT;
    /// s.apply_env_text("RICEMATH_GEOTECH_CONSTANTS__SPEED_OF_LIGHT=3e8\n").unwrap();
    /// assert_eq!(s.get("constants.speed_of_light").unwrap().value(), 3e8);
    /// ```
    pub fn apply_env_text(&mut self, text: &str) -> Result<usize, ConfigError> {
        run(self, Form::Env, text)
    }

    /// Apply one environment variable. Gives `false` when the name is not for this library.
    ///
    /// # Errors
    /// A [`ConfigError`] (line 0) when the name or the value is wrong.
    ///
    /// ```
    /// use ricemath_geotech::settings::Settings;
    /// let mut s = Settings::DEFAULT;
    /// assert!(!s.apply_env_var("HOME", "/root").unwrap());
    /// assert!(s.apply_env_var("RICEMATH_GEOTECH_CONSTANTS__SPEED_OF_LIGHT", "3e8").unwrap());
    /// ```
    pub fn apply_env_var(&mut self, name: &str, value: &str) -> Result<bool, ConfigError> {
        let Some(rest) = name.strip_prefix(PREFIX) else {
            return Ok(false);
        };
        let mut buf = [0u8; KEY_BUFFER];
        let key_span = (0, to_u32(name.len()));
        let Some(key) = env_key(&mut buf, rest) else {
            return Err(fail(ConfigErrorKind::UnknownKey, 0, key_span));
        };
        let item = Item {
            key,
            value,
            line: 0,
            key_span,
            value_span: (0, to_u32(value.len())),
        };
        let p = parse_item(&item)?;
        apply_parsed(self, &p)?;
        Ok(true)
    }

    /// The defaults, then [`Settings::apply_yaml`].
    ///
    /// # Errors
    /// A [`ConfigError`] as for `apply_yaml`.
    ///
    /// ```
    /// use ricemath_geotech::settings::Settings;
    /// let s = Settings::from_yaml("geotech:\n  constants: codata2022\n").unwrap();
    /// assert_eq!(s, Settings::DEFAULT);
    /// ```
    pub fn from_yaml(text: &str) -> Result<Self, ConfigError> {
        let mut s = Self::DEFAULT;
        s.apply_yaml(text)?;
        Ok(s)
    }

    /// The full settings as config text. `from_yaml` of this text gives equal settings.
    ///
    /// ```
    /// use ricemath_geotech::settings::Settings;
    /// let text = Settings::DEFAULT.yaml().to_string();
    /// assert!(text.starts_with("geotech:\n"));
    /// ```
    #[must_use]
    pub fn yaml(&self) -> impl fmt::Display + '_ {
        YamlText(self)
    }

    /// FNV-1a (64 bit) of the bytes of the text of [`Settings::yaml`]. It is not a security hash.
    ///
    /// ```
    /// use ricemath_geotech::settings::Settings;
    /// assert_eq!(Settings::DEFAULT.fingerprint(), Settings::DEFAULT.fingerprint());
    /// ```
    #[must_use]
    pub fn fingerprint(&self) -> u64 {
        struct Fnv(u64);
        impl Write for Fnv {
            fn write_str(&mut self, s: &str) -> fmt::Result {
                for b in s.bytes() {
                    self.0 ^= u64::from(b);
                    self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
                }
                Ok(())
            }
        }
        let mut h = Fnv(0xcbf2_9ce4_8422_2325);
        let _ = write!(h, "{}", self.yaml());
        h.0
    }
}

struct YamlText<'a>(&'a Settings);

impl fmt::Display for YamlText<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = self.0;
        f.write_str("geotech:\n")?;
        for set in &SETS {
            writeln!(f, "  {}:", set.key)?;
            writeln!(f, "    set: {}  # {}", (set.current)(s), (set.current)(s))?;
            for n in &NUMS {
                let Some(name) = n
                    .key
                    .strip_prefix(set.key)
                    .and_then(|r| r.strip_prefix('.'))
                else {
                    continue;
                };
                let m = (n.get)(s);
                let cite = (n.citation)(s);
                if let (0, Some((p, q))) = (
                    m.std_dev().to_bits(),
                    crate::exact::text_fraction(m.value()),
                ) {
                    writeln!(f, "    {name}: {p}/{q}  # {cite}")?;
                } else {
                    writeln!(f, "    {name}: {}  # {cite}", m.value())?;
                }
                if m.std_dev() != 0.0 {
                    writeln!(f, "    {name}_sd: {}  # {cite}", m.std_dev())?;
                }
            }
        }
        for n in &NUMS {
            if SETS.iter().any(|set| n.key.starts_with(set.key)) {
                continue;
            }
            let m = (n.get)(s);
            let cite = (n.citation)(s);
            writeln!(f, "  {}: {}  # {cite}", n.key, m.value())?;
            if m.std_dev() != 0.0 {
                writeln!(f, "  {}_sd: {}  # {cite}", n.key, m.std_dev())?;
            }
        }
        Ok(())
    }
}
