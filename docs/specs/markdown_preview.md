# Spec: Markdown Preview

## What it does
Renders a preview of Markdown files alongside or instead of the editor.

## What the user sees
- Rendered Markdown (headings, lists, code blocks, links, images).
- Scroll sync (if supported).

## Edge cases
- Malformed Markdown: best-effort render.
- Remote images/links: handle safely.
- Large documents: incremental render.

## Reference read
- `FLEET_REF/reconstructed/src/fleet.plugins.markdown.frontend/fleet/plugins/markdown/frontend/preview/` (PreviewThemeVariables, preview modules)
- `FLEET_REF/reconstructed/src/fleet.plugins.markdown/` (markdown modules)
