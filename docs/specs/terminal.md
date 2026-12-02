# Spec: Terminal

## What it does
Embeds an interactive terminal in a tool panel, backed by a PTY.

## What the user sees
- Terminal panel with shell prompt, scrollback, copy/paste.
- Multiple terminal tabs/sessions.

## Edge cases
- Resize handling (PTY size sync).
- Unicode/wide chars.
- Process exit and restart.
- Shell detection per platform.

## Reference read
- `FLEET_REF/reconstructed/src/code-features-terminal-jvm/` (terminal feature module)
- `FLEET_REF/reconstructed/src/fleet.frontend/fleet/frontend/` (tool panel integration)
- Searched: `find ... -maxdepth 1 -type d -iname "*terminal*"`
