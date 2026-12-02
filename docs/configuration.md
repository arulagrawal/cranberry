# Configuration

The config is a shell script at `~/.config/cranberry/cberryrc`, run on startup:

```sh
#!/bin/sh
cberry config gap 8
cberry config padding 8 8 8 8
cberry config animation on
cberry rule float "System Settings"
```

Start from the example config:

```sh
mkdir -p ~/.config/cranberry
curl -L https://raw.githubusercontent.com/emreekici3/cranberry/master/examples/cberryrc -o ~/.config/cranberry/cberryrc
cberry reload
```

| Setting | Description | Default |
|---|---|---|
| `gap` | Space between windows | `8` |
| `padding` | Space around the edges | `8 8 8 8` |
| `animation` | `on` or `off`. Windows slide in 0.25 s on macOS's own curve; neither can be changed | `on` |
| `split_ratio` | Share the old window keeps when split | `0.5` |
| `resize_step` | Step for `cberry resize` | `0.05` |
| `rule_carry` | Let a Space rule carry a new window there, pointer and all, `on` / `off` | `on` |
| `drag_swap` | Swap windows by drag and drop, `on` / `off` | `on` |
| `drag_color` | Drop highlight colour, `RRGGBB` or `RRGGBBAA` | `5e9eff40` |
| `border` | Draw a ring around the focused window, `on` / `off` | `off` |
| `border_color` | The ring's colour, `RRGGBB` or `RRGGBBAA` | `8aa9f8ff` |
| `border_width` | The ring's width in points, `1` to `20` | `2` |
| `border_radius` | How round your windows' corners are, `0` to `40`; `cberry rule border_radius 0 "kitty"` sets it for one app | `12` |
| `mouse_modifier` | Key to hold for mouse moves and resizes: `alt`, `cmd`, `ctrl`, `shift`, `fn` or `off` | `alt` |
| `mouse_insert_modifier` | Also held while moving a window, dropping it splits the window under it instead of swapping: `alt`, `cmd`, `ctrl`, `shift`, `fn` or `off` | `off` |
| `mouse_action1` | Left-drag with the modifier: `move` or `resize` | `move` |
| `mouse_action2` | Right-drag with the modifier: `move` or `resize` | `resize` |
| `mouse_follows_focus` | Move the pointer to windows focused from the keyboard, `on` / `off` | `off` |
| `focus_follows_mouse` | Focus the window under the pointer, `on` / `off` | `off` |
| `log_level` | `error`, `warn`, `info` or `debug`; try `debug` when something misbehaves | `info` |

`cberry rule float "<app>"` keeps an app's windows out of the layout. In rules, use the app name or Accessibility attributes as `cberry query --verbose` (or `cberry query --json`) shows them; on a non-English Mac app names are localized (e.g. `"Sistem Ayarları"`). The built-in float rules use the English names (System Settings, Calculator, Archive Utility), so add your own with the local names.

Any rule (`float`, `tile`, `space`, `grid`, `border_radius`) accepts either a bare app name or one or more attribute flags (all specified flags must match, and later rules override earlier ones):

- `--app` — application name (`kCGWindowOwnerName`)
- `--title` — window title (`AXTitle`; use `""` to match an empty title)
- `--role` — Accessibility role (`AXRole`, e.g. `AXWindow`)
- `--subrole` — Accessibility subrole (`AXSubrole`, e.g. `AXStandardWindow`, `AXDialog`)
- `--parent` — parent `AXApplication` title (`AXParent` -> `AXTitle`)
- `--bundle-id` — application bundle identifier (e.g. `app.zen-browser.zen`)

A pattern between slashes is a regular expression, searched for anywhere in the value, and `!/regex/` negates a regular expression. Use `rule space current` (or `none`) to override an earlier Space rule and leave matching windows on the current Space:

```sh
cberry rule float "/Webex/"                                    # any app with Webex in its name
cberry rule float "/^Zoom/"                                    # names starting with Zoom
cberry rule space 3 "/(?i)slack/"                              # ignoring case
cberry rule space 1 "Zen"                                      # main Zen windows -> Space 1
cberry rule space current --app "Zen" --title "/Little Zen$/"  # keep Little Zen on current Space
cberry rule float --app "Zen" --title "/Little Zen$/"          # float Little Zen, keep main tiled
cberry rule space 1 --app "Zen" --title "!/Little Zen$/"       # or exclude Little Zen with !/regex/
cberry rule grid 6:6:1:1:4:4 --app "Zen" --subrole AXDialog    # float Zen dialogs in the middle
```

Any other pattern must match exactly, so values with brackets or dots need no escaping. By default, cranberry only tiles `AXStandardWindow` windows; rules that explicitly pass `--role` or `--subrole` can also target non-standard windows (such as resizable `AXDialog` windows). `cberry query` ends a floating window's line with the rule that floats it, e.g. `rule: /Webex/`; a window without one matched no rule.

Floating windows cannot be kept above tiled ones without disabling SIP, so cranberry does not try; `cberry raise-floating` brings them all back to the front when you need them.

[Back to the README](../README.md)
