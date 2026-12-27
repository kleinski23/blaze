# Integrated high-resolution cannabis HUD assets

Each file is a separate full-size asset generated with the built-in image tool, not a small sprite extracted from a sheet.

| Asset | Native resolution | Integration |
| --- | --- | --- |
| `breeding-header.webp` | 2172 × 724 | Cannabis breeding and hand-work bench headers |
| `solar-header.webp` | 2172 × 724 | Farm solar setup header |
| `panel-frame.webp` | 1024 × 1536 | Complete nine-slice frame, including all four corner ornaments |
| `utility-socket.webp` | 256 × 256, from the 1254 × 1254 PNG | Five aligned upper-left shortcuts and existing close controls |

The PNGs are the masters; the page uses the WebP copies. `assets.json` records native dimensions. `PROMPTS.md` contains the exact generation prompts. The v1 sheet was used only as a style reference.

Headers render at their natural 3:1 aspect ratio. The frame uses a 220-pixel source slice and a 44-pixel rendered border (28 on phones), preserving the corners while its plain edges resize. Parent traits, meter fill and labels remain live HTML controls.

Action buttons reuse `assets/farm/ui/walnut/` normal, hover and pressed repeatable pieces. The new socket stays square; its live icon or CSS X stays centered. Shortcuts retain 44–54 pixel hit targets in a single five-column row. Existing accessible labels and game commands are preserved.

Styles: `assets/farm/ui/workshops.css` and `assets/farm/ui/controls.css`.
