# Spec: Editor

## What it does
Text editor with multi-caret editing, undo/redo groups, folding, find/replace in buffer, and typing assists (brackets, indentation, comments).

## What the user sees
- Text buffer with gutter (line numbers, folding markers, diagnostics).
- Multiple cursors/selections.
- Find/replace bar within editor.
- Code folding regions.

## Edge cases
- Large files: virtualized rendering, avoid full reflow.
- Multi-caret undo grouping semantics.
- CRLF/LF handling.
- IME/composition input.

## Reference read
- `FLEET_REF/reconstructed/src/fleet.frontend/fleet/frontend/editor/` (EditorActionId, EditorFoldingActionId, EditorSearchActionId, editor modules)
- `FLEET_REF/reconstructed/src/fleet.frontend.ui/fleet/frontend/ui/editor/`
- `FLEET_REF/reconstructed/src/fleet.kernel/fleet/kernel/` (shared data structures)
