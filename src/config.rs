//! Settings. There is no config file format: the config is a
//! shell script (`cberryrc`) that cberry runs at startup, made of `cberry config`
//! and `cberry rule` commands. The same commands change settings at runtime.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;

use crate::geometry::Padding;
use crate::platform::{Modifier, MouseButton, WindowMeta};

/// Criteria a window rule matches against. Every specified field must match
/// (logical AND); each field uses exact comparison or `/regex/`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WindowMatcher {
    pub app: Option<String>,
    pub title: Option<String>,
    pub role: Option<String>,
    pub subrole: Option<String>,
    pub parent: Option<String>,
    pub bundle_id: Option<String>,
}

impl WindowMatcher {
    /// A matcher targeting only an application's name.
    pub fn app(app: impl Into<String>) -> Self {
        Self {
            app: Some(app.into()),
            ..Self::default()
        }
    }

    pub fn is_empty(&self) -> bool {
        self.app.is_none()
            && self.title.is_none()
            && self.role.is_none()
            && self.subrole.is_none()
            && self.parent.is_none()
            && self.bundle_id.is_none()
    }

    /// Whether this matcher explicitly filters by Accessibility role or
    /// subrole, opting in to matching non-standard windows such as `AXDialog`.
    pub fn targets_non_standard(&self) -> bool {
        self.role.is_some() || self.subrole.is_some()
    }

    /// Whether this matcher filters on window `AXTitle`.
    pub fn has_title(&self) -> bool {
        self.title.is_some()
    }

    /// Checks that at least one predicate is set and every `/regex/` is valid.
    pub fn check(&self) -> Result<(), String> {
        if self.is_empty() {
            return Err("rule: missing window matcher".into());
        }
        for pat in [
            &self.app,
            &self.title,
            &self.role,
            &self.subrole,
            &self.parent,
            &self.bundle_id,
        ]
        .into_iter()
        .flatten()
        {
            check_app_pattern(pat)?;
        }
        Ok(())
    }

    /// Whether every specified attribute matches `win`.
    pub fn matches(&self, win: &WindowMeta) -> bool {
        if self.is_empty() {
            return false;
        }
        let check =
            |pat: &Option<String>, val: &str| pat.as_deref().is_none_or(|p| app_matches(p, val));
        check(&self.app, &win.app)
            && check(&self.title, &win.title)
            && check(&self.role, &win.role)
            && check(&self.subrole, &win.subrole)
            && check(&self.parent, &win.parent)
            && check(&self.bundle_id, &win.bundle_id)
    }

    /// Whether two matchers specify the exact same predicates (so a newer rule
    /// replaces the older one).
    pub fn same_as(&self, other: &Self) -> bool {
        let eq = |a: &Option<String>, b: &Option<String>| match (a, b) {
            (Some(a), Some(b)) => same_rule(a, b),
            (None, None) => true,
            _ => false,
        };
        eq(&self.app, &other.app)
            && eq(&self.title, &other.title)
            && eq(&self.role, &other.role)
            && eq(&self.subrole, &other.subrole)
            && eq(&self.parent, &other.parent)
            && eq(&self.bundle_id, &other.bundle_id)
    }
}

/// Quotes a value if it is empty or contains whitespace, quotes, backslashes,
/// or a leading `-` so it round-trips cleanly through the command parser.
pub fn quote_token(value: &str) -> String {
    let needs_quotes = value.is_empty()
        || value.starts_with('-')
        || value
            .chars()
            .any(|c| c.is_whitespace() || c == '"' || c == '\'' || c == '\\');
    if !needs_quotes {
        return value.to_string();
    }
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

impl fmt::Display for WindowMatcher {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(app) = &self.app
            && self.title.is_none()
            && self.role.is_none()
            && self.subrole.is_none()
            && self.parent.is_none()
            && self.bundle_id.is_none()
        {
            return f.write_str(app);
        }
        let mut first = true;
        for (flag, val) in [
            ("--app", &self.app),
            ("--title", &self.title),
            ("--role", &self.role),
            ("--subrole", &self.subrole),
            ("--parent", &self.parent),
            ("--bundle-id", &self.bundle_id),
        ] {
            if let Some(v) = val {
                if !first {
                    f.write_str(" ")?;
                }
                first = false;
                write!(f, "{flag} {}", quote_token(v))?;
            }
        }
        Ok(())
    }
}

/// How long a window takes to slide into place with `animation on`, in
/// seconds: as long as macOS's own (Core Animation's default).
pub const ANIMATION: f64 = 0.25;

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    /// Space between tiled windows, in points.
    pub gap: i32,
    /// Space between the tiled area and the screen edges.
    pub padding: Padding,
    /// How long a window takes to reach its place, in seconds: `ANIMATION`
    /// with `animation on`, `0` with `animation off`.
    pub animation_duration: f64,
    /// Share of the area the existing window keeps when a new one splits it.
    pub split_ratio: f32,
    /// Default amount for `resize` commands, as a fraction of the split.
    pub resize_step: f32,
    /// Kept so older configs still load: cberry no longer polls, it waits
    /// for window, app, Space and display events instead.
    pub poll_interval_ms: u64,
    /// Ordered float/tile rules: `(matcher, float)`. Later matching rules
    /// override earlier ones.
    pub float_rules: Vec<(WindowMatcher, bool)>,
    /// A Space rule may carry a new window there by its title bar, taking
    /// the pointer and the user along, when nothing else moves it.
    pub rule_carry: bool,
    /// Dropping a dragged window onto another one swaps them.
    pub drag_swap: bool,
    /// Drop-target highlight colour, RGBA in 0..=1.
    pub drag_color: [f32; 4],
    /// Draw a ring around the focused window.
    pub border: bool,
    /// The ring's colour, RGBA in 0..=1.
    pub border_color: [f32; 4],
    /// The ring's width, in points.
    pub border_width: i32,
    /// The roundness of windows' corners, for the ring to follow, in points.
    pub border_radius: i32,
    /// Windows that have corners of their own: `(matcher, radius)`.
    pub border_radius_rules: Vec<(WindowMatcher, i32)>,
    /// Held with a click anywhere on a window, moves or resizes it.
    pub mouse_modifier: Option<Modifier>,
    /// Held as well while moving a tiled window with the modifier, dropping
    /// it on another window splits that one instead of swapping with it.
    pub mouse_insert_modifier: Option<Modifier>,
    /// What dragging with the left button (with the modifier) does.
    pub mouse_action1: MouseAction,
    /// What dragging with the right button (with the modifier) does.
    pub mouse_action2: MouseAction,
    /// Focusing a window from the keyboard puts the pointer in its middle.
    pub mouse_follows_focus: bool,
    /// The window under the pointer gets focus (and is raised: macOS has no
    /// focus without raising, short of disabling SIP).
    pub focus_follows_mouse: bool,
    /// How much to log; `None` leaves it as cberry was started with.
    pub log_level: Option<log::LevelFilter>,
    /// Space names, by Space number (from 1, as in Mission Control).
    pub labels: BTreeMap<usize, String>,
    /// New windows sent to a Space: `(matcher, Space number or label, follow)`.
    pub space_rules: Vec<(WindowMatcher, String, bool)>,
    /// New windows floated at a grid cell:
    /// `(matcher, [rows, cols, x, y, w, h])`.
    pub grid_rules: Vec<(WindowMatcher, [u32; 6])>,
    /// Scratchpads: name, app, and where it floats.
    pub scratchpads: Vec<(String, String, [u32; 6])>,
    /// Spaces (numbers or labels) whose windows are not tiled.
    pub float_spaces: Vec<String>,
    /// Keyboard shortcut lines (`cberry bind`).
    pub hotkeys: Vec<String>,
}

/// What a modifier drag does to the window under the pointer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseAction {
    Move,
    Resize,
}

impl MouseAction {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "move" => Some(Self::Move),
            "resize" => Some(Self::Resize),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Move => "move",
            Self::Resize => "resize",
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            gap: 8,
            padding: Padding::uniform(8),
            animation_duration: ANIMATION,
            split_ratio: 0.5,
            resize_step: 0.05,
            poll_interval_ms: 150,
            float_rules: vec![
                (WindowMatcher::app("System Settings"), true),
                (WindowMatcher::app("System Preferences"), true),
                (WindowMatcher::app("Calculator"), true),
                (WindowMatcher::app("Archive Utility"), true),
            ],
            rule_carry: true,
            drag_swap: true,
            drag_color: [0.37, 0.62, 1.0, 0.25],
            border: false,
            border_color: [0.541, 0.663, 0.973, 1.0],
            border_width: 2,
            border_radius: 12,
            border_radius_rules: Vec::new(),
            mouse_modifier: Some(Modifier::Alt),
            mouse_insert_modifier: None,
            mouse_action1: MouseAction::Move,
            mouse_action2: MouseAction::Resize,
            mouse_follows_focus: false,
            focus_follows_mouse: false,
            log_level: None,
            labels: BTreeMap::new(),
            space_rules: Vec::new(),
            grid_rules: Vec::new(),
            scratchpads: Vec::new(),
            float_spaces: Vec::new(),
            hotkeys: Vec::new(),
        }
    }
}

impl Config {
    /// What dragging with `button` and the modifier does.
    pub fn mouse_action(&self, button: MouseButton) -> MouseAction {
        match button {
            MouseButton::Left => self.mouse_action1,
            MouseButton::Right => self.mouse_action2,
        }
    }
}

/// Names accepted by `cberry config`, for help and error messages.
pub const KEYS: &[&str] = &[
    "gap",
    "padding",
    "animation",
    "split_ratio",
    "resize_step",
    "poll_interval",
    "rule_carry",
    "drag_swap",
    "drag_color",
    "border",
    "border_color",
    "border_width",
    "border_radius",
    "mouse_modifier",
    "mouse_insert_modifier",
    "mouse_action1",
    "mouse_action2",
    "mouse_follows_focus",
    "focus_follows_mouse",
    "log_level",
];

/// Whether a rule's pattern matches a window attribute value.
///
/// A pattern between slashes, such as `/Webex/`, is a regular expression
/// searched for anywhere in the value (anchor it with `^` and `$`, ignore case
/// with `(?i)`). Prefixing a regex with `!` (`!/Little Zen$/`) negates it.
/// Any other pattern — including plain names starting with `!` such as
/// `!Tool` — must equal the value exactly. Values are compared without
/// invisible formatting characters and surrounding whitespace: some apps put
/// such characters in their names (WhatsApp reports itself as
/// "\u{200e}WhatsApp"), and the name typed in `cberryrc` cannot contain them.
pub fn app_matches(rule: &str, app: &str) -> bool {
    let rule = clean_str(rule);
    let app = clean_str(app);
    if let Some((negated, regex_rule)) = regex_spec(&rule) {
        let matched = match app_regex(regex_rule) {
            Some(Ok(re)) => re.is_match(&app),
            Some(Err(_)) => return false,
            None => false,
        };
        if negated { !matched } else { matched }
    } else {
        rule == app
    }
}

/// Whether `rule` is a `/regex/` or negated `!/regex/` pattern: returns
/// `(negated, "/.../")`. Plain literals (even starting with `!`) return `None`.
pub fn regex_spec(rule: &str) -> Option<(bool, &str)> {
    if let Some(rest) = rule.strip_prefix('!') {
        if rest.starts_with('/') && rest.ends_with('/') && rest.len() >= 2 {
            return Some((true, rest));
        }
        return None;
    }
    if rule.starts_with('/') && rule.ends_with('/') && rule.len() >= 2 {
        Some((false, rule))
    } else {
        None
    }
}

/// Whether two rules name the same app pattern, so the newer replaces the
/// older. Patterns are compared as written: `WhatsApp` does not replace
/// `/Whats/` even though the regex would match it.
pub fn same_rule(a: &str, b: &str) -> bool {
    clean_str(a) == clean_str(b)
}

/// Checks a rule's pattern before it is stored: a `/regex/` or `!/regex/` must
/// be a valid, non-empty regular expression.
pub fn check_app_pattern(rule: &str) -> Result<(), String> {
    let rule = clean_str(rule);
    if let Some((_, regex_rule)) = regex_spec(&rule)
        && let Some(Err(e)) = app_regex(regex_rule)
    {
        return Err(e);
    }
    Ok(())
}

/// The regular expression of a `/pattern/` rule, compiled once and cached;
/// `None` for a plain app name.
fn app_regex(rule: &str) -> Option<Result<regex::Regex, String>> {
    use std::cell::RefCell;
    use std::collections::HashMap;
    thread_local! {
        static CACHE: RefCell<HashMap<String, Result<regex::Regex, String>>> =
            RefCell::new(HashMap::new());
    }
    let rule = clean_str(rule);
    let source = rule.strip_prefix('/')?.strip_suffix('/')?;
    Some(CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some(cached) = cache.get(rule.as_ref()) {
            return cached.clone();
        }
        let compiled = if source.is_empty() {
            Err(format!("empty regular expression {rule}"))
        } else {
            regex::Regex::new(source).map_err(|e| format!("bad regular expression {rule}: {e}"))
        };
        cache.insert(rule.as_ref().to_owned(), compiled.clone());
        compiled
    }))
}

fn clean_str(name: &str) -> Cow<'_, str> {
    let trimmed = name.trim();
    if !trimmed.chars().any(is_invisible) {
        return Cow::Borrowed(trimmed);
    }
    let visible: String = trimmed.chars().filter(|&c| !is_invisible(c)).collect();
    Cow::Owned(visible.trim().to_string())
}

/// An app name without invisible formatting characters (direction marks,
/// zero-width spaces and joiners, byte order marks, soft hyphens) and
/// without surrounding whitespace.
pub fn clean_app_name(name: &str) -> String {
    clean_str(name).into_owned()
}

fn is_invisible(c: char) -> bool {
    matches!(
        c,
        '\u{00AD}'
            | '\u{200B}'..='\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2060}'..='\u{2064}'
            | '\u{2066}'..='\u{2069}'
            | '\u{FEFF}'
    )
}

/// Parses `RRGGBB` or `RRGGBBAA`, with an optional `#` or `0x` prefix.
fn parse_color(value: &str) -> Option<[f32; 4]> {
    parse_color_or(value, 0.25)
}

/// A colour as `RRGGBB` or `RRGGBBAA`, with `alpha` if it does not say.
fn parse_color_or(value: &str, alpha: f32) -> Option<[f32; 4]> {
    let hex = value
        .strip_prefix('#')
        .or_else(|| value.strip_prefix("0x"))
        .unwrap_or(value);
    if !(hex.len() == 6 || hex.len() == 8) || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let byte = |i: usize| {
        u8::from_str_radix(&hex[i..i + 2], 16)
            .ok()
            .map(|b| f32::from(b) / 255.0)
    };
    let alpha = if hex.len() == 8 { byte(6)? } else { alpha };
    Some([byte(0)?, byte(2)?, byte(4)?, alpha])
}

fn format_color(c: [f32; 4]) -> String {
    let b = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!(
        "{:02x}{:02x}{:02x}{:02x}",
        b(c[0]),
        b(c[1]),
        b(c[2]),
        b(c[3])
    )
}

fn number<T: std::str::FromStr>(key: &str, value: &str) -> Result<T, String> {
    value
        .parse()
        .map_err(|_| format!("{key}: '{value}' is not a valid number"))
}

fn on_off(key: &str, value: &str) -> Result<bool, String> {
    match value {
        "on" | "true" | "yes" | "1" => Ok(true),
        "off" | "false" | "no" | "0" => Ok(false),
        v => Err(format!("{key}: expected on or off, got '{v}'")),
    }
}

fn on_off_name(v: bool) -> String {
    if v { "on" } else { "off" }.to_string()
}

fn one<'a>(key: &str, args: &[&'a str]) -> Result<&'a str, String> {
    match args {
        [v] => Ok(v),
        [] => Err(format!("{key}: missing value")),
        _ => Err(format!("{key}: expected one value")),
    }
}

impl Config {
    /// Applies `cberry config <key> <args...>`.
    pub fn set(&mut self, key: &str, args: &[&str]) -> Result<(), String> {
        match key {
            "gap" => {
                let v: i32 = number(key, one(key, args)?)?;
                if v < 0 {
                    return Err("gap: must not be negative".into());
                }
                self.gap = v;
            }
            "padding" => {
                let v: Vec<i32> = args
                    .iter()
                    .map(|a| number(key, a))
                    .collect::<Result<_, _>>()?;
                if v.iter().any(|x| *x < 0) {
                    return Err("padding: must not be negative".into());
                }
                self.padding = match v[..] {
                    [all] => Padding::uniform(all),
                    [vertical, horizontal] => Padding {
                        top: vertical,
                        right: horizontal,
                        bottom: vertical,
                        left: horizontal,
                    },
                    [top, right, bottom, left] => Padding {
                        top,
                        right,
                        bottom,
                        left,
                    },
                    _ => return Err("padding: give 1, 2 (vertical horizontal) or 4 (top right bottom left) values".into()),
                };
            }
            "animation" => {
                let on = on_off(key, one(key, args)?)?;
                self.animation_duration = if on { ANIMATION } else { 0.0 };
            }
            "split_ratio" => {
                let v: f32 = number(key, one(key, args)?)?;
                if !(0.1..=0.9).contains(&v) {
                    return Err("split_ratio: must be between 0.1 and 0.9".into());
                }
                self.split_ratio = v;
            }
            "resize_step" => {
                let v: f32 = number(key, one(key, args)?)?;
                if !(v > 0.0 && v < 1.0) {
                    return Err("resize_step: must be between 0 and 1".into());
                }
                self.resize_step = v;
            }
            "poll_interval" | "poll_interval_ms" => {
                let v: u64 = number(key, one(key, args)?)?;
                if !(16..=5000).contains(&v) {
                    return Err(format!("{key}: must be between 16 and 5000 ms"));
                }
                self.poll_interval_ms = v;
            }
            "drag_swap" => self.drag_swap = on_off(key, one(key, args)?)?,
            "rule_carry" => self.rule_carry = on_off(key, one(key, args)?)?,
            "mouse_follows_focus" => self.mouse_follows_focus = on_off(key, one(key, args)?)?,
            "focus_follows_mouse" => self.focus_follows_mouse = on_off(key, one(key, args)?)?,
            "log_level" => {
                let v = one(key, args)?;
                self.log_level = match v {
                    "default" => None,
                    "error" => Some(log::LevelFilter::Error),
                    "warn" => Some(log::LevelFilter::Warn),
                    "info" => Some(log::LevelFilter::Info),
                    "debug" => Some(log::LevelFilter::Debug),
                    _ => {
                        return Err(format!(
                            "log_level: expected error, warn, info, debug or default, got '{v}'"
                        ));
                    }
                };
            }
            "drag_color" => {
                let v = one(key, args)?;
                self.drag_color = parse_color(v).ok_or_else(|| {
                    format!("drag_color: '{v}' is not a colour like 5e9eff or 5e9eff40")
                })?;
            }
            "border" => self.border = on_off(key, one(key, args)?)?,
            "border_color" => {
                let v = one(key, args)?;
                self.border_color = parse_color_or(v, 1.0).ok_or_else(|| {
                    format!("border_color: '{v}' is not a colour like 8aa9f8 or 8aa9f8c0")
                })?;
            }
            "border_width" => {
                let v: i32 = number(key, one(key, args)?)?;
                if !(1..=20).contains(&v) {
                    return Err("border_width: must be between 1 and 20".into());
                }
                self.border_width = v;
            }
            "border_radius" => {
                let v: i32 = number(key, one(key, args)?)?;
                if !(0..=40).contains(&v) {
                    return Err("border_radius: must be between 0 and 40".into());
                }
                self.border_radius = v;
            }
            "mouse_modifier" | "mouse_insert_modifier" => {
                let v = one(key, args)?;
                let modifier = match v {
                    "off" | "none" => None,
                    v => Some(Modifier::parse(v).ok_or_else(|| {
                        format!("{key}: expected alt, cmd, ctrl, shift, fn or off, got '{v}'")
                    })?),
                };
                if key == "mouse_modifier" {
                    self.mouse_modifier = modifier;
                } else {
                    self.mouse_insert_modifier = modifier;
                }
            }
            "mouse_action1" | "mouse_action2" => {
                let v = one(key, args)?;
                let action = MouseAction::parse(v)
                    .ok_or_else(|| format!("{key}: expected move or resize, got '{v}'"))?;
                if key == "mouse_action1" {
                    self.mouse_action1 = action;
                } else {
                    self.mouse_action2 = action;
                }
            }
            _ => {
                return Err(format!(
                    "unknown setting '{key}' (settings: {})",
                    KEYS.join(", ")
                ));
            }
        }
        Ok(())
    }

    /// Answers `cberry config <key>`.
    pub fn get(&self, key: &str) -> Result<String, String> {
        Ok(match key {
            "gap" => self.gap.to_string(),
            "padding" => {
                let p = self.padding;
                format!("{} {} {} {}", p.top, p.right, p.bottom, p.left)
            }
            "animation" => on_off_name(self.animation_duration > 0.0),
            "split_ratio" => self.split_ratio.to_string(),
            "resize_step" => self.resize_step.to_string(),
            "poll_interval" | "poll_interval_ms" => self.poll_interval_ms.to_string(),
            "drag_swap" => on_off_name(self.drag_swap),
            "rule_carry" => on_off_name(self.rule_carry),
            "mouse_follows_focus" => on_off_name(self.mouse_follows_focus),
            "focus_follows_mouse" => on_off_name(self.focus_follows_mouse),
            "log_level" => self
                .log_level
                .map_or("default".into(), |l| l.as_str().to_lowercase()),
            "drag_color" => format_color(self.drag_color),
            "border" => on_off_name(self.border),
            "border_color" => format_color(self.border_color),
            "border_width" => self.border_width.to_string(),
            "border_radius" => self.border_radius.to_string(),
            "mouse_modifier" => self
                .mouse_modifier
                .map_or("off", Modifier::name)
                .to_string(),
            "mouse_insert_modifier" => self
                .mouse_insert_modifier
                .map_or("off", Modifier::name)
                .to_string(),
            "mouse_action1" => self.mouse_action1.name().to_string(),
            "mouse_action2" => self.mouse_action2.name().to_string(),
            _ => {
                return Err(format!(
                    "unknown setting '{key}' (settings: {})",
                    KEYS.join(", ")
                ));
            }
        })
    }

    /// `cberry label <n> <name>`. A name belongs to one Space only.
    pub fn set_label(&mut self, n: usize, name: &str) {
        self.labels.retain(|_, l| l != name);
        self.labels.insert(n, name.to_string());
    }

    /// `cberry rule space <space> <matcher>`.
    pub fn set_space_rule(&mut self, matcher: WindowMatcher, space: &str, follow: bool) {
        self.space_rules.retain(|(m, _, _)| !m.same_as(&matcher));
        self.space_rules.push((matcher, space.to_string(), follow));
    }

    /// The last Space rule matching `win`, if any.
    pub fn space_rule_for(&self, win: &WindowMeta) -> Option<(&WindowMatcher, &str, bool)> {
        self.space_rules
            .iter()
            .rev()
            .find(|(m, _, _)| m.matches(win))
            .map(|(m, space, follow)| (m, space.as_str(), *follow))
    }

    /// Whether any rule in the config filters on `AXTitle`.
    pub fn has_title_rules(&self) -> bool {
        self.float_rules.iter().any(|(m, _)| m.has_title())
            || self.space_rules.iter().any(|(m, _, _)| m.has_title())
            || self.grid_rules.iter().any(|(m, _)| m.has_title())
            || self.border_radius_rules.iter().any(|(m, _)| m.has_title())
    }

    /// Whether any border-radius rule filters on `AXTitle`.
    pub fn has_title_border_rules(&self) -> bool {
        self.border_radius_rules.iter().any(|(m, _)| m.has_title())
    }

    /// `cberry scratchpad <name> <app> [rows:cols:x:y:w:h]`.
    pub fn set_scratchpad(&mut self, name: &str, app: &str, grid: [u32; 6]) {
        self.scratchpads.retain(|(n, _, _)| n != name);
        self.scratchpads
            .push((name.to_string(), app.to_string(), grid));
    }

    /// `cberry rule grid <rows:cols:x:y:w:h> <matcher>`.
    pub fn set_grid_rule(&mut self, matcher: WindowMatcher, grid: [u32; 6]) {
        self.grid_rules.retain(|(m, _)| !m.same_as(&matcher));
        self.grid_rules.push((matcher, grid));
    }

    /// The last grid rule matching `win`, if any.
    pub fn grid_rule_for(&self, win: &WindowMeta) -> Option<(&WindowMatcher, [u32; 6])> {
        self.grid_rules
            .iter()
            .rev()
            .find(|(m, _)| m.matches(win))
            .map(|(m, grid)| (m, *grid))
    }

    /// `cberry layout <space> float|bsp`.
    pub fn set_float_space(&mut self, space: &str, float: bool) {
        let n = self.space_number(space);
        let kept: Vec<String> = self
            .float_spaces
            .iter()
            .filter(|s| *s != space && (n.is_none() || self.space_number(s) != n))
            .cloned()
            .collect();
        self.float_spaces = kept;
        if float {
            self.float_spaces.push(space.to_string());
        }
    }

    /// The Space number `space` (a number or a label) stands for.
    pub fn space_number(&self, space: &str) -> Option<usize> {
        space.parse().ok().filter(|n| *n > 0).or_else(|| {
            self.labels
                .iter()
                .find(|(_, l)| l.as_str() == space)
                .map(|(n, _)| *n)
        })
    }

    /// `cberry rule border_radius <radius> <matcher>`.
    pub fn set_border_radius_rule(&mut self, matcher: WindowMatcher, radius: i32) {
        self.border_radius_rules
            .retain(|(m, _)| !m.same_as(&matcher));
        self.border_radius_rules.push((matcher, radius));
    }

    /// The roundness of the ring around `win`.
    pub fn border_radius_for(&self, win: &WindowMeta) -> i32 {
        self.border_radius_rules
            .iter()
            .rev()
            .find(|(m, _)| m.matches(win))
            .map_or(self.border_radius, |(_, radius)| *radius)
    }

    /// `cberry rule float <matcher>` / `cberry rule tile <matcher>`.
    ///
    /// Replaces any rule with the exact same matcher and appends `(matcher, float)`
    /// at the end so later matching rules strictly override earlier ones.
    pub fn set_float_rule(&mut self, matcher: WindowMatcher, float: bool) {
        self.float_rules.retain(|(m, _)| !m.same_as(&matcher));
        self.float_rules.push((matcher, float));
    }

    /// The last float/tile rule matching `win`, if any.
    pub fn float_rule_for(&self, win: &WindowMeta) -> Option<(&WindowMatcher, bool)> {
        self.float_rules
            .iter()
            .rev()
            .find(|(m, _)| m.matches(win))
            .map(|(m, float)| (m, *float))
    }

    /// `cberry rule float <app>` / `cberry rule tile <app>`.
    pub fn set_float_app(&mut self, app: &str, float: bool) {
        self.set_float_rule(WindowMatcher::app(app), float);
    }

    /// Where to look for the config script, in priority order.
    pub fn rc_paths() -> Vec<PathBuf> {
        let mut paths = Vec::new();
        if let Some(p) = std::env::var_os("CBERRY_CONFIG") {
            paths.push(PathBuf::from(p));
        }
        if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME") {
            paths.push(PathBuf::from(xdg).join("cranberry/cberryrc"));
        }
        if let Some(home) = std::env::var_os("HOME") {
            let home = PathBuf::from(home);
            paths.push(home.join(".config/cranberry/cberryrc"));
            paths.push(home.join(".cberryrc"));
        }
        paths
    }

    /// The config script to run, if there is one.
    pub fn find_rc() -> Option<PathBuf> {
        Self::rc_paths().into_iter().find(|p| p.is_file())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_and_get() {
        let mut c = Config::default();
        c.set("gap", &["12"]).unwrap();
        assert_eq!(c.get("gap").unwrap(), "12");

        assert_eq!(c.get("animation").unwrap(), "on");
        c.set("animation", &["off"]).unwrap();
        assert_eq!(c.animation_duration, 0.0);
        assert_eq!(c.get("animation").unwrap(), "off");
        c.set("animation", &["on"]).unwrap();
        assert_eq!(c.animation_duration, ANIMATION);

        c.set("padding", &["40", "8", "8", "8"]).unwrap();
        assert_eq!(c.get("padding").unwrap(), "40 8 8 8");
        c.set("padding", &["10", "20"]).unwrap();
        assert_eq!(c.get("padding").unwrap(), "10 20 10 20");
        c.set("padding", &["5"]).unwrap();
        assert_eq!(c.padding, Padding::uniform(5));
    }

    #[test]
    fn rejects_bad_values() {
        let mut c = Config::default();
        assert!(c.set("gap", &[]).is_err());
        assert!(c.set("gap", &["-1"]).is_err());
        assert!(c.set("gap", &["wide"]).is_err());
        assert!(c.set("gap", &["1", "2"]).is_err());
        assert!(c.set("padding", &["1", "2", "3"]).is_err());
        assert!(c.set("split_ratio", &["1.5"]).is_err());
        assert!(c.set("animation", &["0.3"]).is_err(), "on or off only");
        assert!(c.set("colour", &["red"]).is_err());
        assert!(c.get("colour").is_err());
        assert_eq!(c, Config::default(), "failed sets change nothing");
    }

    #[test]
    fn the_curve_and_speed_are_fixed() {
        let mut c = Config::default();
        for key in [
            "animation_duration",
            "animation_speed",
            "animation_easing",
            "easing",
        ] {
            assert!(c.set(key, &["1"]).is_err(), "{key}");
        }
    }

    #[test]
    fn drag_settings() {
        let mut c = Config::default();
        c.set("drag_color", &["#ff8000"]).unwrap();
        assert_eq!(c.get("drag_color").unwrap(), "ff800040");
        c.set("drag_color", &["0x00ff0080"]).unwrap();
        assert_eq!(c.get("drag_color").unwrap(), "00ff0080");
        assert!(c.set("drag_color", &["red"]).is_err());
        assert!(c.set("drag_color", &["12345"]).is_err());
        c.set("drag_swap", &["off"]).unwrap();
        assert!(!c.drag_swap);
        assert!(c.set("drag_swap", &["maybe"]).is_err());
    }

    #[test]
    fn mouse_settings() {
        let mut c = Config::default();
        assert_eq!(c.get("mouse_modifier").unwrap(), "alt");
        c.set("mouse_modifier", &["cmd"]).unwrap();
        assert_eq!(c.mouse_modifier, Some(Modifier::Cmd));
        c.set("mouse_modifier", &["off"]).unwrap();
        assert_eq!(c.mouse_modifier, None);
        assert_eq!(c.get("mouse_modifier").unwrap(), "off");
        assert!(c.set("mouse_modifier", &["hyper"]).is_err());
        assert_eq!(c.get("mouse_insert_modifier").unwrap(), "off");
        c.set("mouse_insert_modifier", &["cmd"]).unwrap();
        assert_eq!(c.mouse_insert_modifier, Some(Modifier::Cmd));
        assert_eq!(c.get("mouse_insert_modifier").unwrap(), "cmd");
        assert!(c.set("mouse_insert_modifier", &["hyper"]).is_err());
        c.set("mouse_action1", &["resize"]).unwrap();
        c.set("mouse_action2", &["move"]).unwrap();
        assert_eq!(c.mouse_action(MouseButton::Left), MouseAction::Resize);
        assert_eq!(c.mouse_action(MouseButton::Right), MouseAction::Move);
        assert!(c.set("mouse_action1", &["swap"]).is_err());
        c.set("mouse_follows_focus", &["on"]).unwrap();
        c.set("focus_follows_mouse", &["on"]).unwrap();
        assert!(c.mouse_follows_focus && c.focus_follows_mouse);
        assert_eq!(c.get("focus_follows_mouse").unwrap(), "on");
        assert!(c.set("focus_follows_mouse", &["sometimes"]).is_err());
    }

    #[test]
    fn labels_and_space_rules() {
        let mut c = Config::default();
        c.set_label(2, "web");
        c.set_label(3, "web"); // moved
        c.set_label(1, "general");
        assert_eq!(c.space_number("web"), Some(3));
        assert_eq!(c.space_number("general"), Some(1));
        assert_eq!(c.space_number("4"), Some(4));
        assert_eq!(c.space_number("0"), None);
        assert_eq!(c.space_number("music"), None);
        c.set_float_space("web", true);
        c.set_float_space("3", false); // the same Space, by number
        assert!(c.float_spaces.is_empty());
        c.set_space_rule(WindowMatcher::app("Safari"), "web", false);
        c.set_space_rule(WindowMatcher::app("Safari"), "2", true);
        assert_eq!(
            c.space_rules,
            vec![(WindowMatcher::app("Safari"), "2".into(), true)]
        );
    }

    #[test]
    fn rules_match_apps_with_invisible_characters_in_their_names() {
        assert!(app_matches("WhatsApp", "\u{200e}WhatsApp"));
        assert!(app_matches("\u{200e}WhatsApp", "WhatsApp"));
        assert!(app_matches(" Safari ", "Safari\u{feff}"));
        assert!(!app_matches("WhatsApp", "WhatsApp Beta"));
        assert!(!app_matches("whatsapp", "WhatsApp"));
        let mut c = Config::default();
        c.set_float_app("WhatsApp", true);
        c.set_float_app("\u{200e}WhatsApp", true);
        assert_eq!(c.float_rules.len(), Config::default().float_rules.len() + 1);
    }

    #[test]
    fn regex_rules() {
        assert!(app_matches("/Webex/", "Cisco Webex Meetings"));
        assert!(app_matches("/Webex/", "Webex"));
        assert!(app_matches("/^Webex$/", "Webex"));
        assert!(!app_matches("/^Webex$/", "Cisco Webex Meetings"));
        assert!(app_matches("/(?i)whatsapp/", "\u{200e}WhatsApp"));
        assert!(app_matches("/^WhatsApp$/", "\u{200e}WhatsApp"));
        assert!(!app_matches("/webex/", "Webex"));
        // A plain name is still matched exactly, even with regex characters.
        assert!(app_matches("Code (Insiders)", "Code (Insiders)"));
        assert!(!app_matches("Code (Insiders)", "Code X"));
        // Only a name between slashes is a pattern.
        assert!(!app_matches("/Webex", "Webex"));
        assert!(app_matches("/Webex", "/Webex"));
    }

    #[test]
    fn bad_regex_rules_are_rejected_and_never_match() {
        assert!(check_app_pattern("/Webex/").is_ok());
        assert!(check_app_pattern("!/Little Zen$/").is_ok());
        assert!(check_app_pattern("!Tool").is_ok());
        assert!(check_app_pattern("WhatsApp").is_ok());
        assert!(check_app_pattern("(").is_ok());
        assert!(check_app_pattern("/(/").is_err());
        assert!(check_app_pattern("!/(/").is_err());
        assert!(check_app_pattern("//").is_err());
        assert!(check_app_pattern("!//").is_err());
        assert!(!app_matches("/(/", "("));
        assert!(!app_matches("!/(/", "("));
        assert!(app_matches("!/Little Zen$/", "Docs — Zen"));
        assert!(!app_matches("!/Little Zen$/", "Docs — Little Zen"));
        assert!(app_matches("!/^AXDialog$/", "AXStandardWindow"));
        assert!(!app_matches("!/^AXDialog$/", "AXDialog"));
        // Literal names starting with `!` remain exact matches (not negations).
        assert!(app_matches("!Tool", "!Tool"));
        assert!(!app_matches("!Tool", "Terminal"));
    }

    #[test]
    fn a_rule_replaces_only_the_same_pattern() {
        let mut c = Config::default();
        c.set_float_app("/Whats/", true);
        c.set_float_app("WhatsApp", true);
        assert!(
            c.float_rules
                .contains(&(WindowMatcher::app("/Whats/"), true))
        );
        assert!(
            c.float_rules
                .contains(&(WindowMatcher::app("WhatsApp"), true))
        );
        c.set_float_app("/Whats/", false);
        assert!(
            !c.float_rules
                .contains(&(WindowMatcher::app("/Whats/"), true))
        );
        assert!(
            c.float_rules
                .contains(&(WindowMatcher::app("WhatsApp"), true))
        );
        c.set_space_rule(WindowMatcher::app("/Webex/"), "2", false);
        c.set_space_rule(WindowMatcher::app("/Webex/"), "3", false);
        assert_eq!(
            c.space_rules,
            vec![(WindowMatcher::app("/Webex/"), "3".into(), false)]
        );
    }

    #[test]
    fn float_rules() {
        let mut c = Config::default();
        c.set_float_app("Finder", true);
        c.set_float_app("Finder", true);
        assert_eq!(
            c.float_rules
                .iter()
                .filter(|(m, f)| *f && *m == WindowMatcher::app("Finder"))
                .count(),
            1
        );
        c.set_float_app("Calculator", false);
        assert!(
            !c.float_rules
                .contains(&(WindowMatcher::app("Calculator"), true))
        );
    }

    #[test]
    fn window_matcher_checks_all_specified_attributes() {
        let zen_main = WindowMeta {
            app: "Zen".into(),
            title: "GitHub — Zen Browser".into(),
            role: "AXWindow".into(),
            subrole: "AXStandardWindow".into(),
            parent: "Zen".into(),
            bundle_id: "app.zen-browser.zen".into(),
            tileable: true,
            movable: true,
            can_move: true,
            can_resize: true,
        };
        let little_zen = WindowMeta {
            title: "Little Zen".into(),
            subrole: "AXDialog".into(),
            tileable: false,
            movable: false,
            ..zen_main.clone()
        };

        let by_title = WindowMatcher {
            app: Some("Zen".into()),
            title: Some("/Little/".into()),
            ..WindowMatcher::default()
        };
        assert!(!by_title.matches(&zen_main));
        assert!(by_title.matches(&little_zen));
        assert!(!by_title.targets_non_standard());

        let by_subrole = WindowMatcher {
            bundle_id: Some("app.zen-browser.zen".into()),
            subrole: Some("AXDialog".into()),
            ..WindowMatcher::default()
        };
        assert!(!by_subrole.matches(&zen_main));
        assert!(by_subrole.matches(&little_zen));
        assert!(by_subrole.targets_non_standard());

        let empty_title = WindowMatcher {
            app: Some("Zen".into()),
            title: Some(String::new()),
            ..WindowMatcher::default()
        };
        assert!(empty_title.check().is_ok());
        let untitled = WindowMeta {
            title: String::new(),
            ..zen_main.clone()
        };
        assert!(empty_title.matches(&untitled));
        assert!(!empty_title.matches(&zen_main));

        // Display keeps app-only rules bare and formats multi-attribute matchers as flags.
        assert_eq!(WindowMatcher::app("/Webex/").to_string(), "/Webex/");
        assert_eq!(
            WindowMatcher {
                app: Some("Zen".into()),
                title: Some("Little Zen".into()),
                subrole: Some("AXDialog".into()),
                ..WindowMatcher::default()
            }
            .to_string(),
            "--app Zen --title \"Little Zen\" --subrole AXDialog"
        );
        assert_eq!(empty_title.to_string(), "--app Zen --title \"\"");
    }

    #[test]
    fn later_rules_override_earlier_broader_rules() {
        let mut c = Config::default();
        let zen_main = WindowMeta {
            app: "Zen".into(),
            title: "Docs — Zen Browser".into(),
            role: "AXWindow".into(),
            subrole: "AXStandardWindow".into(),
            parent: "Zen".into(),
            bundle_id: "app.zen-browser.zen".into(),
            tileable: true,
            movable: true,
            can_move: true,
            can_resize: true,
        };
        let little_zen = WindowMeta {
            title: "Quick Lookup".into(),
            ..zen_main.clone()
        };
        c.set_float_rule(WindowMatcher::app("Zen"), true);
        c.set_float_rule(
            WindowMatcher {
                app: Some("Zen".into()),
                title: Some("/Zen Browser$/".into()),
                ..WindowMatcher::default()
            },
            false,
        );
        assert_eq!(c.float_rule_for(&little_zen).map(|(_, f)| f), Some(true));
        assert_eq!(c.float_rule_for(&zen_main).map(|(_, f)| f), Some(false));
    }

    #[test]
    fn tile_rule_overrides_earlier_regex_even_after_exact_float() {
        let mut c = Config::default();
        c.set_float_app("/Zen/", true);
        c.set_float_app("Zen", true);
        c.set_float_app("Zen", false);

        let zen = WindowMeta {
            app: "Zen".into(),
            ..WindowMeta::default()
        };
        let zen_nightly = WindowMeta {
            app: "Zen Nightly".into(),
            ..WindowMeta::default()
        };
        assert_eq!(c.float_rule_for(&zen).map(|(_, f)| f), Some(false));
        assert_eq!(c.float_rule_for(&zen_nightly).map(|(_, f)| f), Some(true));
    }

    #[test]
    fn tile_rule_overrides_earlier_overlapping_title_float_rule() {
        let mut c = Config::default();
        c.set_float_rule(
            WindowMatcher {
                app: Some("Zen".into()),
                title: Some("Preview".into()),
                ..WindowMatcher::default()
            },
            true,
        );
        c.set_float_app("Zen", true);
        c.set_float_app("Zen", false);

        let preview = WindowMeta {
            app: "Zen".into(),
            title: "Preview".into(),
            ..WindowMeta::default()
        };
        assert_eq!(c.float_rule_for(&preview).map(|(_, f)| f), Some(false));
    }

    #[test]
    fn every_key_round_trips() {
        let c = Config::default();
        for key in KEYS {
            let value = c.get(key).unwrap();
            let args: Vec<&str> = value.split(' ').collect();
            let mut copy = c.clone();
            copy.set(key, &args).unwrap();
            assert_eq!(copy.get(key).unwrap(), value, "{key}");
        }
    }

    #[test]
    fn a_border_colour_is_opaque_unless_it_says_otherwise() {
        let mut c = Config::default();
        c.set("border_color", &["ffffff"]).unwrap();
        assert_eq!(c.border_color, [1.0, 1.0, 1.0, 1.0]);
        c.set("border_color", &["ffffff80"]).unwrap();
        assert!((c.border_color[3] - 0.502).abs() < 0.01);
    }
}
