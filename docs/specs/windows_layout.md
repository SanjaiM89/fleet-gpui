# Spec: Windows, Tool Panels, Tab Groups, Splits

## What it does
Manages the main window layout: editor area with tab groups and splits, tool panels (left/right/bottom), and panel visibility/toggles.

## What the user sees
- Central editor area split into tab groups (horizontal/vertical splits).
- Tabs within groups; active tab highlighted; close/reorder.
- Tool panels docked to sides/bottom with toggle buttons.
- Resizable splitters between panels and editor groups.

## Edge cases
- Closing last tab in a group collapses group (unless it's the last group).
- Dragging tabs between groups/splits.
- Panel state persisted per workspace.
- Minimum sizes for panels/editor to prevent unusable layout.

## Reference read
- `FLEET_REF/reconstructed/src/fleet.frontend/fleet/frontend/layout/`
- `FLEET_REF/reconstructed/src/fleet.frontend.ui/fleet/frontend/ui/`
- `FLEET_REF/reconstructed/src/fleet.frontend/fleet/frontend/` (window/panel/tab entities)
