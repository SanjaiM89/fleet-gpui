# Spec: Image Viewer

## What it does
Displays image files in a viewer tab.

## What the user sees
- Image rendered with zoom/fit controls.
- Basic metadata (dimensions, size) if available.

## Edge cases
- Large images: scale efficiently.
- Unsupported formats: clear error.
- Animated images: optional support (if in reference).

## Reference read
- `FLEET_REF/reconstructed/src/fleet.plugins.imageViewer.frontend/`
- `FLEET_REF/reconstructed/src/fleet.frontend.ui/fleet/frontend/ui/`
