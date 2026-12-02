# Spec: Notifications

## What it does
Shows transient and persistent notifications for background tasks, errors, and actions.

## What the user sees
- Toast/notification area with message, severity, optional actions.
- Notification center/history (verify presence in reference during implementation).

## Edge cases
- Many notifications: stack/collapse.
- Action buttons invoke commands.
- Dismissible vs persistent.

## Reference read
- `FLEET_REF/reconstructed/src/fleet.frontend/fleet/frontend/` (notification components)
- `FLEET_REF/reconstructed/src/fleet.frontend.ui/fleet/frontend/ui/`
