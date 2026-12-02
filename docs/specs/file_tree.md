# Spec: File Tree

## What it does
Shows workspace files/directories in a hierarchical tree. Supports expand/collapse, open file, create/rename/delete/move, and reveal active file.

## What the user sees
- Tree view in a side panel with file/folder icons.
- Context menu for file operations.
- Active file highlighted; optional auto-reveal.

## Edge cases
- Large directories: lazy loading.
- File system changes: watch and refresh.
- Symlinks and permission errors.
- Unsaved buffers vs on-disk state.

## Reference read
- `FLEET_REF/reconstructed/src/fleet.frontend/fleet/frontend/` (file tree/workspace UI components)
- `FLEET_REF/reconstructed/src/code-files-jvm/`
- `FLEET_REF/reconstructed/src/code-files-model-jvm/`
- `FLEET_REF/reconstructed/src/fleet.frontend/fleet/frontend/` (file tree/workspace UI components)
- Searched: `find ... -maxdepth 1 -type d -iname "*files*"`
