# Spec: Actions and Commands (P2.1)

## What it does
Provides a central action registry. Each action has a stable string id, a handler, and an enablement predicate.

## Behavior
- Action IDs are stable strings loaded from reference-derived data (no invented names).
- Registry supports registration, lookup by id, listing, and execution dispatch.
- Enablement predicate determines whether action is available in a given context.

## Edge cases
- Duplicate registration: reject or replace with explicit policy.
- Unknown action id: return error, not panic.
- Handler may be unbound initially; execution returns a clear "not bound" result.

## Reference read
- `FLEET_REF/reconstructed/src/fleet.frontend/fleet/frontend/actions/` (ActionIdValidator, FleetAction*, action entities)
- `FLEET_REF/reconstructed/src/**/*ActionId*.java` (107 files, action id definitions)
- `FLEET_REF/reconstructed/src/**/*.json` keymap files (action id references)
