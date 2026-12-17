# Tripo prompt composer plugin

A self-contained add-on for the Tripo tab of Orchard Farm Workspace. It turns modular asset packs into ready-to-paste Tripo prompts while keeping the collection, style and presentation editable in one place.

![Prompt composer open over the Tripo workspace](preview.png)

## Use it

1. Open **Tripo** in the workspace and choose **Prompt composer** in the toolbar. The command palette also lists **Tripo prompt composer**.
2. Pick a collection from its group: **Buildings** (house exterior, cabin kit, town houses and shops, house parts), **Interiors** (interior decoration), **Outdoors** (outdoor design, trees and shrubs, wild weeds, crops and garden plants, cannabis strains), **Materials** (building material parts), **Watercraft** (boats and watercraft) and **Props** (decorations and props). Every built-in collection has 12 pieces.
3. Pick or edit a style. **Signature styles** cover the original cozy looks, while **Material studies** cover timber and fieldstone, thatch and bamboo, terracotta and limewash, copper and slate, driftwood and sailcloth, wrought iron and brick, glasshouse brass, and enamel and painted steel. Built-in styles can be changed directly, restored with **Reset built-in style**, or saved as new styles with **Save style**.
4. Edit the piece list, scale rule, subject phrase or presentation. The preview updates live.
5. Choose **Sheet of separate pieces** for the original 12-piece sheet prompt, or **One piece at a time** to write a prompt for a single chosen piece.
6. Choose **Copy prompt** and paste it into Tripo Studio.

Custom collections and styles are stored in this browser profile, so edited built-in collections can be restored with **Reset built-in collection** and custom ones can be removed with **Delete custom collection** / **Delete custom style**. The composer uses these local-storage keys:

- `orchard-workspace.composer.styles.v1`
- `orchard-workspace.composer.collections.v1`
- `orchard-workspace.composer.state.v1`

No external service or build step is required.

## Files

- `presets.js` holds the built-in collections, piece lists and style paragraphs. Edit this file to add or change shipped presets.
- `prompt.js` holds spreadsheet-style list parsing, layout phrasing, storage merging and prompt composition. It has no DOM dependencies.
- `index.js` creates the toolbar button and dialog, wires the form, saves changes and handles copy, reset, delete and save actions.
- `style.css` scopes all dialog styling to the composer so the rest of the workspace is untouched.
- The host page loads the plugin with one stylesheet link and one module script. The only other host change is the command-palette entry.

## Adding presets

Built-in collections and styles live in `DEFAULT_COLLECTIONS` and `DEFAULT_STYLES` in `presets.js`. A collection has a name, an `id`, a picker `group`, a subject phrase, a `use` phrase, a `scale` rule and an array of `items`. A style has an `id`, a name, a picker `group` and a paragraph of `text`. User edits are merged over these defaults by `id`, so adding a new built-in later still appears for profiles that already saved composer data.

## Tests

The pure prompt logic is covered by `desktop/tripo-prompt.test.cjs`:

```powershell
node desktop/tripo-prompt.test.cjs
```

The workspace also loads the plugin stylesheet and script from `index.html`; after editing the plugin, run `scripts/copy-workspace.ps1 -WebOutput target/web` so the desktop app serves the updated files.
