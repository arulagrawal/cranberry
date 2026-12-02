# Commands

`<dir>` is `left`, `down`, `up`, `right` (or `h`, `j`, `k`, `l`).

### Windows

| Command | What it does |
|---|---|
| `cberry focus <dir>` | Focus the neighbouring window |
| `cberry swap <dir>` | Swap with the neighbouring window |
| `cberry warp <dir>` | Move into the neighbouring window's place, splitting it |
| `cberry resize <dir> [amount]` | Move a border of a tiled window; a floating one keeps its top-left corner, `right`/`down` grow it and `left`/`up` shrink it |
| `cberry zoom [fullscreen\|parent]` | Grow the window over the others, or put it back; a floating window covers the screen |

### Layout

| Command | What it does |
|---|---|
| `cberry rotate` | Rotate the layout 90° |
| `cberry flip` | Swap the two halves of a split |
| `cberry toggle-split` | Switch a split between side by side and stacked |
| `cberry balance [area]` | Undo every resize; `area` gives every window the same area |

### Floating

| Command | What it does |
|---|---|
| `cberry float [rows:cols:x:y:w:h]` | Float or tile the focused window; with a grid cell, it floats there |
| `cberry raise-floating` | Bring floating windows to the front |
| `cberry grid <rows:cols:x:y:w:h>` | Float the window at a grid cell; `6:6:1:1:4:4` centres it |

### Spaces & displays

| Command | What it does |
|---|---|
| `cberry space <space> [--skip-empty]` | Switch to a Space: a number, a label, `next`, `prev` or `recent` (`--skip-empty` skips empty Spaces for `next`/`prev`, wrapping around) |
| `cberry send <space>` | Move the focused window to a Space, by the same names |
| `cberry send-display <next\|prev\|n>` | Move the focused window to another display |
| `cberry label [<n> <name>]` | Name Space `n`; alone, list the Spaces |
| `cberry layout <space> bsp\|float` | Tile a Space, or leave its windows where you put them |

### Scratchpads

| Command | What it does |
|---|---|
| `cberry scratchpad <name> "<app>" [rows:cols:x:y:w:h]` | Keep an app at hand; it floats at the grid cell, the middle by default |
| `cberry scratchpad toggle <name>` | Bring it here in focus, start it if needed, or put it away |

### Rules

`<match>` is either an app name (e.g. `"System Settings"`) or one or more attribute flags: `--app`, `--title`, `--role`, `--subrole`, `--parent`, `--bundle-id`. Every value supports exact matching, `/regex/`, and negated `!/regex/` (e.g. `!/Little Zen$/`).

| Command | What it does |
|---|---|
| `cberry rule float\|tile <match>` | Never tile matching windows, or tile them (later rules override earlier ones) |
| `cberry rule space <space\|current> <match> [--follow]` | Send matching new windows to a Space (`current`/`none` overrides an earlier Space rule to keep windows on the current Space); with `--follow`, go there too |
| `cberry rule grid <rows:cols:x:y:w:h> <match>` | Open matching new windows floating at a grid cell |
| `cberry rule border_radius <radius> <match>` | Set how round the border around matching windows is |

### Service

| Command | What it does |
|---|---|
| `cberry install` / `uninstall` | Add or remove the login service |
| `cberry start` / `stop` / `restart` | Control the service |
| `cberry run` | Run in the terminal instead of as a service |
| `cberry reload` | Reload the config: cberry starts over, so the layout is read again from where the windows are |
| `cberry config <key> [value]` | Show or change a setting |
| `cberry bind ['<hotkey>']` | Add a keyboard shortcut; alone, list them |
| `cberry query [--verbose\|--json\|--spaces]` | List windows (`--verbose` / `-v` shows full Accessibility attributes), or the Spaces as JSON |
| `cberry doctor` | Check the setup and say what to fix |
| `cberry version` | Print the version |

[Back to the README](../README.md)
