# Spec: Run Configurations with Output

## What it does
Defines and runs configurations (commands/tasks), showing output in a run/output panel.

## What the user sees
- Run configuration selector and run/debug actions.
- Output console with stdout/stderr, exit code, rerun/stop.

## Edge cases
- Long-running processes: stream output, allow stop.
- Working directory and env vars.
- Multiple concurrent runs.

## Reference read
- `FLEET_REF/reconstructed/src/fleet.plugins.run.frontend/`
- `FLEET_REF/reconstructed/src/fleet.plugins.run.common/`
- `FLEET_REF/reconstructed/src/fleet.plugins.run.workspace/`
- `FLEET_REF/reconstructed/src/fleet.plugins.run.protocol/`
- `FLEET_REF/reconstructed/src/fleet.frontend/fleet/frontend/` (run UI)
