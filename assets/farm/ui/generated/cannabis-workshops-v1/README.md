# Cannabis workshop HUD sprites

New artwork generated with the built-in image generation tool. The existing walnut/brass workshop atlas supplied the style reference.

- `hud-sprites.png`: transparent 1254 × 1254 RGBA source sheet.
- `atlas.json`: measured pixel rectangles for 18 sprites. The generated sheet is visually arranged in four rows; use these rectangles rather than assuming uniform cells.
- `sprites.css`: native-size background-position classes. Combine `cannabis-hud-sprite` with a named `cannabis-hud-*` class.
- `PROMPT.md`: exact generation prompt.

## Contents

Complete breeding and solar frames with inset green wells and decorated bottom corners; cannabis breeding and solar header plaques; four gold primary button states; four jade secondary button states; mother and pollen-donor slots; an empty battery track; close, back and confirm controls.

Keep labels, trait values, charge fill and keyboard hints live. Preserve sprite proportions. Use a dedicated nine-slice export before stretching a frame to arbitrary dimensions. Existing `assets/farm/ui/walnut/` button pieces remain available for responsive repeatable controls.

This is a new asset pack. The currently integrated workshop HUD skin is preserved until these new sprites are wired into it.
