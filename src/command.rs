//! Commands accepted over the socket (`cberry <command>`).

use crate::config::{WindowMatcher, check_app_pattern, quote_token};
use crate::geometry::Direction;

/// How far `cberry zoom` grows a window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zoom {
    /// The whole tiling area.
    Fullscreen,
    /// The area it shares with its sibling.
    Parent,
}

/// Which display `cberry send-display` means. Displays are numbered from 1,
/// left to right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayTarget {
    Next,
    Prev,
    Number(usize),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    /// Focus the neighbouring window.
    Focus(Direction),
    /// Swap the focused window with its neighbour.
    Swap(Direction),
    /// Move the focused window into its neighbour's place: the neighbour
    /// splits as it would for a new window, and the window keeps the side
    /// it came from.
    Warp(Direction),
    /// Move a border of the focused window, or for a floating one grow
    /// (`right`, `down`) or shrink (`left`, `up`) it from its top-left
    /// corner; amount defaults to `resize_step`.
    Resize(Direction, Option<f32>),
    /// Rotate the whole layout 90° clockwise.
    Rotate,
    /// Swap the two halves of the focused window's split.
    Flip,
    /// Switch the focused window's split between side by side and stacked.
    ToggleSplit,
    /// Undo every resize: each split back to `split_ratio`, as the windows
    /// were laid out when they opened.
    Balance,
    /// Give every window the same area.
    BalanceArea,
    /// Let the focused window cover the whole screen (or the area of its
    /// split, for [`Zoom::Parent`]) over the others, or put it back.
    Zoom(Zoom),
    /// Take the focused window out of the layout, or put it back.
    ToggleFloat,
    /// Float the focused window at a grid cell, or tile it if it floats.
    ToggleFloatAt([u32; 6]),
    /// Bring every floating window on the current Space to the front.
    RaiseFloating,
    /// Float the focused window and put it at a grid cell:
    /// `[rows, cols, x, y, w, h]`.
    Grid([u32; 6]),
    /// Re-read windows and snap everything back into place.
    Retile,
    /// Re-run the config script from a clean slate.
    Reload,
    /// `config <key>` prints a setting, `config <key> <value...>` changes it.
    Config { key: String, args: Vec<String> },
    /// Never tile (`float`) or tile (`tile`) matching windows.
    Rule { float: bool, matcher: WindowMatcher },
    /// Send matching windows to a Space when they open. `space` is a
    /// Space number or label, looked up when a window opens.
    SpaceRule {
        space: String,
        matcher: WindowMatcher,
        /// Go there with the window.
        follow: bool,
    },
    /// Float matching windows at a grid cell when they open:
    /// `[rows, cols, x, y, w, h]`.
    GridRule {
        grid: [u32; 6],
        matcher: WindowMatcher,
    },
    /// Keep an app at hand: a name, its app, and where it floats.
    Scratchpad {
        name: String,
        app: String,
        grid: [u32; 6],
    },
    /// Show the scratchpad here, or put it away.
    ScratchpadToggle(String),
    /// How round the ring around matching windows is.
    BorderRadiusRule { radius: i32, matcher: WindowMatcher },
    /// Name a Space (numbered from 1, as in Mission Control); `None` lists
    /// the Spaces and their names.
    Label(Option<(usize, String)>),
    /// Move the focused window to a Space, by number or label.
    Send(String),
    /// Move the focused window into another display's layout.
    SendDisplay(DisplayTarget),
    /// Switch to a Space, by number, label, `next`, `prev`, or `recent`.
    /// With `skip_empty`, `next` and `prev` skip empty Spaces (wrapping around).
    Space { space: String, skip_empty: bool },
    /// Tile a Space's windows (`float: false`) or leave them alone.
    Layout { space: String, float: bool },
    /// Add a keyboard shortcut line; `None` lists them.
    Bind(Option<String>),
    /// List managed windows.
    Query,
    /// List managed windows with full Accessibility details.
    QueryVerbose,
    /// List managed windows as JSON.
    QueryJson,
    /// List the Spaces of the current display as JSON.
    QuerySpaces,
    /// The version of the running window manager.
    DaemonVersion,
    /// Stop the window manager.
    Quit,
}

pub const USAGE: &str = "\
commands:
  focus  <left|right|up|down>
  swap   <left|right|up|down>
  warp   <left|right|up|down>             move into the neighbour's place, splitting it
  resize <left|right|up|down> [amount]   e.g. resize right 0.1
  rotate | flip | toggle-split
  balance [area]                           undo resizes; area: give all windows the same area
  zoom [fullscreen|parent]                 toggle zoom for the focused window
  float [r:c:x:y:w:h]                      toggle tiling for the focused window; with a
                                           grid cell, it floats there
  raise-floating                           bring floating windows to the front
  grid <r:c:x:y:w:h>                       float the focused window at a grid cell,
                                           e.g. grid 6:6:1:1:4:4 (centred)
  space <space> [--skip-empty]             switch to a Space, also next, prev or recent
                                           (--skip-empty skips empty Spaces for next/prev)
  layout <space> <bsp|float>               tile a Space, or leave its windows be
  send <space>                             move the focused window to a Space, also next,
                                           prev or recent
  send-display <next|prev|n>               move the focused window to another display
  query [--verbose|--json|--spaces]        list windows, AX details, or Spaces as JSON
  retile | reload | quit

settings (put these in ~/.config/cranberry/cberryrc):
  config <key> [value]       e.g. config animation off, config gap 10
                             keys: gap, padding, animation (on|off),
                             split_ratio, resize_step, rule_carry, poll_interval
  rule <float|tile> <match>  e.g. rule float System Settings
                             or rule float --app Zen --title '/Little/' --subrole AXDialog
  rule space <space> <match> [--follow]
                             e.g. rule space web Safari
  rule grid <r:c:x:y:w:h> <match>
                             open matching windows floating at a grid cell,
                             e.g. rule grid 4:4:3:0:1:1 Calculator (top right)
  rule border_radius <radius> <match>
                             how round the border around matching windows is,
                             e.g. rule border_radius 0 kitty
  <match> is an app name or flags: --app, --title, --role, --subrole, --parent, --bundle-id
  label [<n> <name>]         name Space n, e.g. label 2 web; alone, list Spaces
  bind ['<hotkey>']          a keyboard shortcut, e.g. bind 'alt - h : cberry focus left';
                             alone, list them
  <space> is a Space number (from 1) or a label";

impl Command {
    pub fn parse(line: &str) -> Result<Self, String> {
        let words: Vec<&str> = line.split_whitespace().collect();
        let dir = |i: usize| -> Result<Direction, String> {
            let w = words.get(i).ok_or("missing direction")?;
            Direction::parse(w).ok_or_else(|| format!("unknown direction '{w}'"))
        };
        let no_args = |cmd: Command| {
            if words.len() == 1 {
                Ok(cmd)
            } else {
                Err(format!("'{}' takes no arguments", words[0]))
            }
        };
        let cmd = match words.first().copied() {
            None => return Err("empty command".into()),
            Some("focus") => Command::Focus(dir(1)?),
            Some("swap") => Command::Swap(dir(1)?),
            Some("warp") => Command::Warp(dir(1)?),
            Some("resize") => {
                let amount = match words.get(2) {
                    None => None,
                    Some(a) => {
                        let v: f32 = a.parse().map_err(|_| format!("bad amount '{a}'"))?;
                        if !(v > 0.0 && v < 1.0) {
                            return Err("amount must be between 0 and 1".into());
                        }
                        Some(v)
                    }
                };
                Command::Resize(dir(1)?, amount)
            }
            Some("rotate") => no_args(Command::Rotate)?,
            Some("flip") => no_args(Command::Flip)?,
            Some("toggle-split") => no_args(Command::ToggleSplit)?,
            Some("balance") => match words.get(1).copied() {
                None => Command::Balance,
                Some("area") => Command::BalanceArea,
                Some(other) => return Err(format!("balance: unknown option '{other}'")),
            },
            Some("zoom") => Command::Zoom(match words.get(1).copied() {
                None | Some("fullscreen") => Zoom::Fullscreen,
                Some("parent") => Zoom::Parent,
                Some(other) => return Err(format!("zoom: unknown mode '{other}'")),
            }),
            Some("float") => match words.get(1) {
                None => Command::ToggleFloat,
                Some(grid) => Command::ToggleFloatAt(parse_grid(grid)?),
            },
            Some("raise-floating") => no_args(Command::RaiseFloating)?,
            Some("grid") => Command::Grid(parse_grid(
                words.get(1).ok_or("grid: missing rows:cols:x:y:w:h")?,
            )?),
            Some("retile") => no_args(Command::Retile)?,
            Some("reload") => no_args(Command::Reload)?,
            Some("bind") => {
                // The rest of the line as it is: commands keep their spacing.
                let rest = line.trim_start().strip_prefix("bind").unwrap_or("").trim();
                return Ok(Command::Bind((!rest.is_empty()).then(|| rest.to_string())));
            }
            Some("query") => match words.get(1).copied() {
                None => Command::Query,
                Some("--verbose" | "-v") => Command::QueryVerbose,
                Some("--json") => Command::QueryJson,
                Some("--spaces") => Command::QuerySpaces,
                Some(other) => return Err(format!("query: unknown option '{other}'")),
            },
            Some("daemon-version") => no_args(Command::DaemonVersion)?,
            Some("quit") => no_args(Command::Quit)?,
            Some("config") => {
                let key = words.get(1).ok_or("config: missing setting name")?;
                return Ok(Command::Config {
                    key: (*key).to_string(),
                    args: words[2..].iter().map(|w| w.to_string()).collect(),
                });
            }
            Some("send") => Command::Send(
                words
                    .get(1)
                    .ok_or("send: missing Space number or label")?
                    .to_string(),
            ),
            Some("send-display") => {
                let w = words
                    .get(1)
                    .ok_or("send-display: missing next, prev or a display number")?;
                if words.len() > 2 {
                    return Err("send-display takes one argument".into());
                }
                Command::SendDisplay(match *w {
                    "next" => DisplayTarget::Next,
                    "prev" => DisplayTarget::Prev,
                    n => match n.parse::<usize>() {
                        Ok(n) if n >= 1 => DisplayTarget::Number(n),
                        _ => return Err(format!("unknown display '{n}'")),
                    },
                })
            }
            Some("space") => {
                let mut space: Option<&str> = None;
                let mut skip_empty = false;
                for &w in &words[1..] {
                    if w == "--skip-empty" {
                        if skip_empty {
                            return Err("space: duplicate --skip-empty".into());
                        }
                        skip_empty = true;
                    } else if w.starts_with("--") {
                        return Err(format!("space: unknown option '{w}'"));
                    } else if space.is_none() {
                        space = Some(w);
                    } else {
                        return Err("too many arguments for 'space'".into());
                    }
                }
                let space = space.ok_or("space: missing Space number or label")?;
                if skip_empty && !matches!(space, "next" | "prev") {
                    return Err("space: --skip-empty only applies to next and prev".into());
                }
                return Ok(Command::Space {
                    space: space.to_string(),
                    skip_empty,
                });
            }
            Some("layout") => {
                let space = words
                    .get(1)
                    .ok_or("layout: missing Space number or label")?;
                let float = match words.get(2).copied() {
                    Some("float") => true,
                    Some("bsp" | "tile") => false,
                    _ => return Err("layout: expected bsp or float".into()),
                };
                Command::Layout {
                    space: (*space).to_string(),
                    float,
                }
            }
            Some("label") => match words.len() {
                1 => Command::Label(None),
                3 => {
                    let n: usize =
                        words[1].parse().ok().filter(|n| *n > 0).ok_or_else(|| {
                            format!("label: '{}' is not a Space number", words[1])
                        })?;
                    let name = words[2];
                    if name.parse::<usize>().is_ok() {
                        return Err("label: a label cannot be a number".into());
                    }
                    Command::Label(Some((n, name.to_string())))
                }
                _ => {
                    return Err(
                        "label: expected a Space number and a name, e.g. label 2 web".into(),
                    );
                }
            },
            Some("scratchpad") if words.get(1) == Some(&"toggle") => {
                let name = words.get(2).ok_or("scratchpad toggle: missing name")?;
                return Ok(Command::ScratchpadToggle((*name).to_string()));
            }
            Some("scratchpad") => {
                const USE: &str = "usage: scratchpad <name> <app> [rows:cols:x:y:w:h]";
                let name = words.get(1).ok_or(USE)?;
                let last = words.last().filter(|w| w.contains(':'));
                let grid = last.map_or(Ok(SCRATCHPAD_GRID), |g| parse_grid(g))?;
                let end = words.len() - usize::from(last.is_some());
                if end < 3 {
                    return Err(USE.into());
                }
                let app = words[2..end].join(" ");
                check_app_pattern(&app)?;
                if crate::config::regex_spec(&app).is_some() {
                    return Err("scratchpad: the app must be a name, not a pattern".into());
                }
                return Ok(Command::Scratchpad {
                    name: (*name).to_string(),
                    app,
                    grid,
                });
            }
            Some("rule") => return parse_rule(line),
            Some(other) => return Err(format!("unknown command '{other}'")),
        };
        let max_words = match cmd {
            Command::Focus(_)
            | Command::Swap(_)
            | Command::Warp(_)
            | Command::BalanceArea
            | Command::Zoom(_)
            | Command::Grid(_)
            | Command::ToggleFloatAt(_)
            | Command::QueryVerbose
            | Command::QueryJson
            | Command::QuerySpaces
            | Command::Send(_)
            | Command::SendDisplay(_) => 2,
            Command::Resize(..) | Command::Label(_) | Command::Layout { .. } => 3,
            _ => 1,
        };
        if words.len() > max_words {
            return Err(format!("too many arguments for '{}'", words[0]));
        }
        Ok(cmd)
    }
}

/// Joins CLI arguments into a wire command line. For `rule` commands, quotes
/// arguments that would otherwise lose empty values, spaces, or leading `-`
/// when sent over the line-based socket.
pub fn format_cli_line(args: &[String]) -> String {
    if args.first().map(String::as_str) != Some("rule") {
        return args.join(" ");
    }
    let prefix = match args.get(1).map(String::as_str) {
        Some("space" | "grid" | "border_radius") => 3,
        _ => 2,
    };
    let mut parts = Vec::with_capacity(args.len());
    let mut expect_value = false;
    for (i, arg) in args.iter().enumerate() {
        if i < prefix {
            parts.push(arg.clone());
            continue;
        }
        if expect_value {
            parts.push(quote_token(arg));
            expect_value = false;
        } else if is_matcher_value_flag(arg) {
            parts.push(arg.clone());
            expect_value = true;
        } else if arg == "--follow" || arg.starts_with("--") {
            parts.push(arg.clone());
        } else if arg.is_empty()
            || arg
                .chars()
                .any(|c| c.is_whitespace() || c == '"' || c == '\'' || c == '\\')
        {
            parts.push(quote_token(arg));
        } else {
            parts.push(arg.clone());
        }
    }
    parts.join(" ")
}

fn is_matcher_value_flag(arg: &str) -> bool {
    matches!(
        arg,
        "--app" | "--title" | "--role" | "--subrole" | "--parent" | "--bundle-id"
    )
}

fn parse_rule(line: &str) -> Result<Command, String> {
    let tokens = split_tokens(line)?;
    let kind = tokens.get(1).map(|(s, _)| s.as_str());
    match kind {
        Some("grid") => {
            let spec = tokens
                .get(2)
                .map(|(s, _)| s.as_str())
                .ok_or("rule grid: missing rows:cols:x:y:w:h")?;
            let grid = parse_grid(spec)?;
            let (matcher, _) = parse_matcher(&tokens[3..], false)?;
            Ok(Command::GridRule { grid, matcher })
        }
        Some("border_radius") => {
            const USE: &str = "usage: rule border_radius <radius> <match>";
            let radius = tokens.get(2).map(|(s, _)| s.as_str()).ok_or(USE)?;
            let radius = radius
                .parse()
                .ok()
                .filter(|r| (0..=40).contains(r))
                .ok_or("rule border_radius: must be between 0 and 40")?;
            if tokens.len() < 4 {
                return Err(USE.into());
            }
            let (matcher, _) = parse_matcher(&tokens[3..], false)?;
            Ok(Command::BorderRadiusRule { radius, matcher })
        }
        Some("space") => {
            let space = tokens
                .get(2)
                .map(|(s, _)| s.as_str())
                .ok_or("rule space: missing Space number or label")?;
            let (matcher, follow) = parse_matcher(&tokens[3..], true)?;
            Ok(Command::SpaceRule {
                space: space.to_string(),
                matcher,
                follow,
            })
        }
        Some("float") => {
            let (matcher, _) = parse_matcher(&tokens[2..], false)?;
            Ok(Command::Rule {
                float: true,
                matcher,
            })
        }
        Some("tile") => {
            let (matcher, _) = parse_matcher(&tokens[2..], false)?;
            Ok(Command::Rule {
                float: false,
                matcher,
            })
        }
        _ => Err("rule: expected 'float', 'tile', 'space', 'grid' or 'border_radius'".into()),
    }
}

/// Tokenizes a command line into `(value, was_quoted)` pairs. Supports single
/// quotes `'...'` and double quotes `"..."` (with `\"` and `\\` escapes) when
/// a quote opens a token; mid-token quotes (e.g. `Bob's`) are kept literal.
fn split_tokens(input: &str) -> Result<Vec<(String, bool)>, String> {
    let mut out = Vec::new();
    let mut chars = input.chars().peekable();
    while let Some(&c) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
            continue;
        }
        match c {
            '"' => {
                chars.next();
                let mut buf = String::new();
                let mut closed = false;
                while let Some(ch) = chars.next() {
                    match ch {
                        '"' => {
                            closed = true;
                            break;
                        }
                        '\\' => match chars.peek().copied() {
                            Some('"') => {
                                chars.next();
                                buf.push('"');
                            }
                            Some('\\') => {
                                chars.next();
                                buf.push('\\');
                            }
                            _ => buf.push('\\'),
                        },
                        other => buf.push(other),
                    }
                }
                if !closed {
                    return Err("rule: unterminated double quote".into());
                }
                out.push((buf, true));
            }
            '\'' => {
                chars.next();
                let mut buf = String::new();
                let mut closed = false;
                for ch in chars.by_ref() {
                    if ch == '\'' {
                        closed = true;
                        break;
                    }
                    buf.push(ch);
                }
                if !closed {
                    return Err("rule: unterminated single quote".into());
                }
                out.push((buf, true));
            }
            _ => {
                let mut buf = String::new();
                while let Some(&ch) = chars.peek() {
                    if ch.is_whitespace() {
                        break;
                    }
                    chars.next();
                    buf.push(ch);
                }
                out.push((buf, false));
            }
        }
    }
    Ok(out)
}

fn parse_matcher(
    tokens: &[(String, bool)],
    allow_follow: bool,
) -> Result<(WindowMatcher, bool), String> {
    let mut matcher = WindowMatcher::default();
    let mut positional: Vec<&str> = Vec::new();
    let mut seen_flag = false;
    let mut follow = false;
    let mut i = 0;

    while i < tokens.len() {
        let (tok, quoted) = &tokens[i];
        if !quoted && tok == "--follow" && allow_follow {
            follow = true;
            i += 1;
            continue;
        }
        if !quoted && tok.starts_with("--") {
            seen_flag = true;
            let flag = tok.as_str();
            let slot = match flag {
                "--app" => &mut matcher.app,
                "--title" => &mut matcher.title,
                "--role" => &mut matcher.role,
                "--subrole" => &mut matcher.subrole,
                "--parent" => &mut matcher.parent,
                "--bundle-id" => &mut matcher.bundle_id,
                _ => return Err(format!("rule: unknown option '{flag}'")),
            };
            if slot.is_some() {
                return Err(format!("rule: duplicate option '{flag}'"));
            }
            i += 1;
            let Some((first, first_quoted)) = tokens.get(i) else {
                return Err(format!("rule: missing value for '{flag}'"));
            };
            if !first_quoted && first.starts_with("--") {
                return Err(format!("rule: missing value for '{flag}'"));
            }
            if *first_quoted {
                *slot = Some(first.clone());
                i += 1;
            } else {
                let mut parts = vec![first.as_str()];
                i += 1;
                while let Some((next, next_quoted)) = tokens.get(i) {
                    if *next_quoted || next.starts_with("--") {
                        break;
                    }
                    parts.push(next.as_str());
                    i += 1;
                }
                *slot = Some(parts.join(" "));
            }
            continue;
        }
        if seen_flag {
            return Err(format!("rule: unexpected argument '{tok}'"));
        }
        positional.push(tok.as_str());
        i += 1;
    }

    if !positional.is_empty() {
        if matcher.app.is_some() {
            return Err("rule: specify the app either positionally or with --app, not both".into());
        }
        matcher.app = Some(positional.join(" "));
    }
    matcher.check()?;
    Ok((matcher, follow))
}

/// Parses `rows:cols:x:y:w:h`, checking that the cell lies inside the grid.
/// Where a scratchpad floats unless it says: the middle of the display.
const SCRATCHPAD_GRID: [u32; 6] = [6, 6, 1, 1, 4, 4];

pub fn parse_grid(spec: &str) -> Result<[u32; 6], String> {
    let bad = || format!("grid: expected rows:cols:x:y:w:h, got '{spec}'");
    let nums = spec
        .split(':')
        .map(|n| n.parse::<u32>().map_err(|_| bad()))
        .collect::<Result<Vec<_>, _>>()?;
    let grid: [u32; 6] = nums.try_into().map_err(|_| bad())?;
    let [rows, cols, x, y, w, h] = grid;
    if rows == 0 || cols == 0 || w == 0 || h == 0 {
        return Err("grid: rows, cols, width and height must be at least 1".into());
    }
    if x + w > cols || y + h > rows {
        return Err(format!(
            "grid: cell {x}:{y}:{w}:{h} does not fit a {rows}x{cols} grid"
        ));
    }
    Ok(grid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_spaces() {
        assert_eq!(
            Command::parse("label 2 web"),
            Ok(Command::Label(Some((2, "web".into()))))
        );
        assert_eq!(Command::parse("label"), Ok(Command::Label(None)));
        assert!(Command::parse("label 0 web").is_err());
        assert!(Command::parse("label web 2").is_err());
        assert!(Command::parse("label 2 3").is_err());
        assert!(Command::parse("label 2").is_err());
        assert_eq!(
            Command::parse("rule space web Google Chrome"),
            Ok(Command::SpaceRule {
                space: "web".into(),
                matcher: WindowMatcher::app("Google Chrome"),
                follow: false,
            })
        );
        assert_eq!(
            Command::parse("rule space web Safari --follow"),
            Ok(Command::SpaceRule {
                space: "web".into(),
                matcher: WindowMatcher::app("Safari"),
                follow: true,
            })
        );
        assert_eq!(
            Command::parse("scratchpad term kitty"),
            Ok(Command::Scratchpad {
                name: "term".into(),
                app: "kitty".into(),
                grid: SCRATCHPAD_GRID,
            })
        );
        assert_eq!(
            Command::parse("scratchpad notes Sticky Notes 4:4:1:1:2:2"),
            Ok(Command::Scratchpad {
                name: "notes".into(),
                app: "Sticky Notes".into(),
                grid: [4, 4, 1, 1, 2, 2],
            })
        );
        assert_eq!(
            Command::parse("scratchpad toggle term"),
            Ok(Command::ScratchpadToggle("term".into()))
        );
        assert!(Command::parse("scratchpad term").is_err());
        assert!(Command::parse("scratchpad toggle").is_err());
        assert!(Command::parse("scratchpad term /kitty/").is_err());
        assert!(Command::parse("rule space web").is_err());
        assert!(Command::parse("rule space web --follow").is_err());
    }

    #[test]
    fn parses_balance() {
        assert_eq!(Command::parse("balance"), Ok(Command::Balance));
        assert_eq!(Command::parse("balance area"), Ok(Command::BalanceArea));
        assert!(Command::parse("balance width").is_err());
        assert!(Command::parse("balance area now").is_err());
    }

    #[test]
    fn parses_warp() {
        assert_eq!(
            Command::parse("warp left"),
            Ok(Command::Warp(Direction::Left))
        );
        assert_eq!(Command::parse("warp j"), Ok(Command::Warp(Direction::Down)));
        assert!(Command::parse("warp").is_err());
        assert!(Command::parse("warp left now").is_err());
    }

    #[test]
    fn parses_grid_rules() {
        assert_eq!(
            Command::parse("rule grid 4:4:3:0:1:1 System Settings"),
            Ok(Command::GridRule {
                grid: [4, 4, 3, 0, 1, 1],
                matcher: WindowMatcher::app("System Settings"),
            })
        );
        assert!(Command::parse("rule grid 4:4:3:0:1:1").is_err());
        assert!(Command::parse("rule grid 4:4:3:0:2:1 Finder").is_err());
        assert!(Command::parse("rule grid 0:4:0:0:1:1 Finder").is_err());
        assert!(Command::parse("rule grid 4:4:0:0:1 Finder").is_err());
        assert!(Command::parse("rule grid a:4:0:0:1:1 Finder").is_err());
        assert_eq!(Command::parse("send 3"), Ok(Command::Send("3".into())));
        assert_eq!(
            Command::parse("send next"),
            Ok(Command::Send("next".into()))
        );
        assert!(Command::parse("send 3 now").is_err());
        assert_eq!(
            Command::parse("space web"),
            Ok(Command::Space {
                space: "web".into(),
                skip_empty: false,
            })
        );
        assert_eq!(
            Command::parse("space next --skip-empty"),
            Ok(Command::Space {
                space: "next".into(),
                skip_empty: true,
            })
        );
        assert_eq!(
            Command::parse("space --skip-empty prev"),
            Ok(Command::Space {
                space: "prev".into(),
                skip_empty: true,
            })
        );
        assert!(Command::parse("space").is_err());
        assert!(Command::parse("space 2 --skip-empty").is_err());
        assert!(Command::parse("space recent --skip-empty").is_err());
        assert!(Command::parse("space next --skip-empty --skip-empty").is_err());
        assert!(Command::parse("space next --unknown").is_err());
        assert!(Command::parse("space next prev").is_err());
        assert_eq!(
            Command::parse("layout coding float"),
            Ok(Command::Layout {
                space: "coding".into(),
                float: true
            })
        );
        assert_eq!(
            Command::parse("layout 3 bsp"),
            Ok(Command::Layout {
                space: "3".into(),
                float: false
            })
        );
        assert!(Command::parse("layout 3").is_err());
        assert!(Command::parse("layout 3 stack").is_err());
        assert!(Command::parse("send").is_err());
        assert!(Command::parse("send-display").is_err());
        assert!(Command::parse("send-display 0").is_err());
        assert!(Command::parse("send-display left").is_err());
        assert_eq!(
            Command::parse("send-display next"),
            Ok(Command::SendDisplay(DisplayTarget::Next))
        );
        assert_eq!(
            Command::parse("send-display 2"),
            Ok(Command::SendDisplay(DisplayTarget::Number(2)))
        );
        assert!(Command::parse("send 1 2").is_err());
    }

    #[test]
    fn parses() {
        assert_eq!(
            Command::parse("focus left"),
            Ok(Command::Focus(Direction::Left))
        );
        assert_eq!(
            Command::parse("  swap   j "),
            Ok(Command::Swap(Direction::Down))
        );
        assert_eq!(
            Command::parse("resize up"),
            Ok(Command::Resize(Direction::Up, None))
        );
        assert_eq!(
            Command::parse("resize right 0.1"),
            Ok(Command::Resize(Direction::Right, Some(0.1)))
        );
        assert_eq!(Command::parse("toggle-split"), Ok(Command::ToggleSplit));
        assert_eq!(Command::parse("float"), Ok(Command::ToggleFloat));
        assert_eq!(Command::parse("zoom"), Ok(Command::Zoom(Zoom::Fullscreen)));
        assert_eq!(
            Command::parse("zoom fullscreen"),
            Ok(Command::Zoom(Zoom::Fullscreen))
        );
        assert_eq!(
            Command::parse("zoom parent"),
            Ok(Command::Zoom(Zoom::Parent))
        );
        assert_eq!(Command::parse("raise-floating"), Ok(Command::RaiseFloating));
        assert_eq!(
            Command::parse("grid 6:6:1:1:4:4"),
            Ok(Command::Grid([6, 6, 1, 1, 4, 4]))
        );
        assert!(Command::parse("grid").is_err());
        assert!(Command::parse("grid 2:2:1:0:2:1").is_err());
        assert!(Command::parse("grid 2:2:0:0:1:1 extra").is_err());
        assert_eq!(
            Command::parse("config animation off"),
            Ok(Command::Config {
                key: "animation".into(),
                args: vec!["off".into()]
            })
        );
        assert_eq!(
            Command::parse("config gap"),
            Ok(Command::Config {
                key: "gap".into(),
                args: vec![]
            })
        );
        assert_eq!(
            Command::parse("rule float System Settings"),
            Ok(Command::Rule {
                float: true,
                matcher: WindowMatcher::app("System Settings"),
            })
        );
    }

    #[test]
    fn regex_rules() {
        assert_eq!(
            Command::parse("rule float /Cisco Webex/"),
            Ok(Command::Rule {
                float: true,
                matcher: WindowMatcher::app("/Cisco Webex/"),
            })
        );
        assert!(Command::parse("rule float /(/").is_err());
        assert!(Command::parse("rule space 2 /[/").is_err());
        assert!(Command::parse("rule grid 2:2:0:0:1:1 //").is_err());
    }

    #[test]
    fn rejects() {
        assert!(Command::parse("").is_err());
        assert!(Command::parse("focus").is_err());
        assert!(Command::parse("focus sideways").is_err());
        assert!(Command::parse("focus left now").is_err());
        assert!(Command::parse("resize left 2").is_err());
        assert!(Command::parse("rotate 1").is_err());
        assert!(Command::parse("zoom big").is_err());
        assert!(Command::parse("zoom parent now").is_err());
        assert!(Command::parse("dance").is_err());
        assert!(Command::parse("config").is_err());
        assert!(Command::parse("rule float").is_err());
        assert!(Command::parse("rule hide Finder").is_err());
    }

    #[test]
    fn query_can_ask_for_json_or_verbose() {
        assert_eq!(Command::parse("query"), Ok(Command::Query));
        assert_eq!(Command::parse("query --verbose"), Ok(Command::QueryVerbose));
        assert_eq!(Command::parse("query -v"), Ok(Command::QueryVerbose));
        assert_eq!(Command::parse("query --json"), Ok(Command::QueryJson));
        assert_eq!(Command::parse("query --spaces"), Ok(Command::QuerySpaces));
        assert!(Command::parse("query --xml").is_err());
        assert!(Command::parse("query --verbose extra").is_err());
    }

    #[test]
    fn border_radius_rules() {
        assert_eq!(
            Command::parse("rule border_radius 0 Google Chrome"),
            Ok(Command::BorderRadiusRule {
                radius: 0,
                matcher: WindowMatcher::app("Google Chrome"),
            })
        );
        assert!(Command::parse("rule border_radius").is_err());
        assert!(Command::parse("rule border_radius 0").is_err());
        assert!(Command::parse("rule border_radius 99 kitty").is_err());
        assert!(Command::parse("rule border_radius round kitty").is_err());
    }

    #[test]
    fn precise_rule_flags_and_quoting() {
        assert_eq!(
            Command::parse("rule float --app Zen --title /Little Zen/ --subrole AXDialog"),
            Ok(Command::Rule {
                float: true,
                matcher: WindowMatcher {
                    app: Some("Zen".into()),
                    title: Some("/Little Zen/".into()),
                    subrole: Some("AXDialog".into()),
                    ..WindowMatcher::default()
                },
            })
        );
        assert_eq!(
            Command::parse(
                r#"rule tile --app "Zen Browser" --title "" --role AXWindow --parent "Zen" --bundle-id app.zen-browser.zen"#
            ),
            Ok(Command::Rule {
                float: false,
                matcher: WindowMatcher {
                    app: Some("Zen Browser".into()),
                    title: Some(String::new()),
                    role: Some("AXWindow".into()),
                    parent: Some("Zen".into()),
                    bundle_id: Some("app.zen-browser.zen".into()),
                    ..WindowMatcher::default()
                },
            })
        );
        // Positional app with a literal apostrophe parses without error.
        assert_eq!(
            Command::parse("rule float Bob's App"),
            Ok(Command::Rule {
                float: true,
                matcher: WindowMatcher::app("Bob's App"),
            })
        );
        // Positional app combined with flags.
        assert_eq!(
            Command::parse("rule float Zen --subrole AXDialog"),
            Ok(Command::Rule {
                float: true,
                matcher: WindowMatcher {
                    app: Some("Zen".into()),
                    subrole: Some("AXDialog".into()),
                    ..WindowMatcher::default()
                },
            })
        );
        // `--follow` may appear anywhere in `rule space`.
        assert_eq!(
            Command::parse("rule space web --follow --app Zen --title '/Little/'"),
            Ok(Command::SpaceRule {
                space: "web".into(),
                matcher: WindowMatcher {
                    app: Some("Zen".into()),
                    title: Some("/Little/".into()),
                    ..WindowMatcher::default()
                },
                follow: true,
            })
        );
        assert_eq!(
            Command::parse("rule grid 6:6:1:1:4:4 --subrole AXDialog"),
            Ok(Command::GridRule {
                grid: [6, 6, 1, 1, 4, 4],
                matcher: WindowMatcher {
                    subrole: Some("AXDialog".into()),
                    ..WindowMatcher::default()
                },
            })
        );
        assert_eq!(
            Command::parse(
                "rule border_radius 0 --bundle-id app.zen-browser.zen --subrole AXDialog"
            ),
            Ok(Command::BorderRadiusRule {
                radius: 0,
                matcher: WindowMatcher {
                    bundle_id: Some("app.zen-browser.zen".into()),
                    subrole: Some("AXDialog".into()),
                    ..WindowMatcher::default()
                },
            })
        );
        // CLI formatting round-trips empty strings, double spaces, and leading `--`.
        let args: Vec<String> = [
            "rule",
            "float",
            "--app",
            "Zen  Browser",
            "--title",
            "",
            "--parent",
            "--odd",
        ]
        .into_iter()
        .map(String::from)
        .collect();
        let line = format_cli_line(&args);
        assert_eq!(
            Command::parse(&line),
            Ok(Command::Rule {
                float: true,
                matcher: WindowMatcher {
                    app: Some("Zen  Browser".into()),
                    title: Some(String::new()),
                    parent: Some("--odd".into()),
                    ..WindowMatcher::default()
                },
            })
        );
        // Invalid flag forms are rejected.
        assert!(Command::parse("rule float --unknown Zen").is_err());
        assert!(Command::parse("rule float --app").is_err());
        assert!(Command::parse("rule float --title --app Zen").is_err());
        assert!(Command::parse("rule float --app Zen --app Safari").is_err());
        assert!(Command::parse("rule float Zen --app Safari").is_err());
        assert!(Command::parse("rule float --title /(/").is_err());
        assert!(Command::parse("rule float --title \"unterminated").is_err());
        assert!(Command::parse("rule float --title \"Little\" extra").is_err());
    }

    #[test]
    fn float_can_name_a_grid_cell() {
        assert_eq!(Command::parse("float"), Ok(Command::ToggleFloat));
        assert_eq!(
            Command::parse("float 6:6:1:1:4:4"),
            Ok(Command::ToggleFloatAt([6, 6, 1, 1, 4, 4]))
        );
        assert!(Command::parse("float nowhere").is_err());
        assert!(Command::parse("float 6:6:1:1:4:4 more").is_err());
    }
}
