# Generated HUD assets

These assets are the named source artwork for the farm HUD. Use the individual PNGs for fixed-size controls and the atlas PNGs as source references for future crops.

- `parchment-*`: upper-left paper style.
- `walnut-*`: upper-right carved wood style.
- `*-button-normal` / `*-button-pressed`: button states.
- `*-icon-*`: cleaned 8×8 icon-sheet crops.
- `*-hud-atlas.png`: original empty box sheet.
- `hud-icons-atlas.png`: original 8×8 icon sheet.

Keep raster UI assets aspect-preserving. Do not replace these with inline SVG or stretch a fixed-size asset into a different aspect ratio. For a resizable control, use an existing repeatable frame or create a new named frame asset first.
