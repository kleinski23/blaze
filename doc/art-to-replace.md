# SVG art to replace with assets

Every picture drawn as inline SVG in `web/index.html` is a stand-in. Replace them with rendered assets later. Find one by the name in the last column.

## Breeding bench (do these first: they are the largest on screen)

| Art | Shows | Find by |
|---|---|---|
| Mortar and pestle | Crush step; the pestle is the `tool` path | `data-art="craft-mortar"` |
| Flask | Warm step; the liquid is the `brew` path | `data-art="craft-flask"` |
| Flower, ripe and closed | Dust step, five of them | `data-art="craft-bloom"` |

## Kitchen

| Art | Find by |
|---|---|
| Cook at the fire, make soup, soup pan | `kitchen-open`, `cook-soup`, `.pan.soup` |
| Grill it, grill pan | `cook-grill`, `.pan.grill` |

## Map and boat

| Art | Find by |
|---|---|
| Compass or radar face and wind arrow | `viewBox="140 100 120 120"`, `radar-wind`, `wind-arrow` |
| World map: the land (painted by `scripts/draw-map.py` from the real coast), and the roads, buildings and lighthouse over it (`assets/farm/ui/town-map.js`) | `assets/farm/ui/map/valley.webp` |
| Country path and ravine tiles in the Town Editor | `web/workspace/town-editor.js`, in `LAYOUT` |
| More button | `id="farm-more"` |

## Football

| Art | Find by |
|---|---|
| Crests of the five clubs, each also as a picture in `assets/farm/football/` | `fb-crest-blaze`, `fb-crest-town`, `fb-crest-harbour`, `fb-crest-foundry`, `fb-crest-summit` |
| Tick and padlock on the clubs to play | `fb-i-tick`, `fb-i-lock` |
| Cup beside its holders in the league table | `fb-i-cup`, `assets/farm/football/cup.png` |
| Twenty-one pictures on the touch buttons | `fb-i-shoot` and neighbours |
| Ball, chalked circle and stitched panels of the touch controls | `assets/farm/ui/football.css`, under "Under the thumbs" |

## Interface icons

| Group | Icons | Find by |
|---|---|---|
| Chat | Emote face | `aria-label="Emotes"` |
| Build bar | Select, remove, road, turn left and right, copy, undo, town editor, done | `data-action="build-select"` and neighbours |
| Arrange bar | Turn left and right, put back, place, remove, undo | `#farm-arrange` |
| Hotbar | Previous row, next row, add row, remove row | `hotbar-up`, `hotbar-down`, `hotbar-add`, `hotbar-remove` |
| Town editor | Edit, town, delete | the last three SVGs in the file |

## Build bar pictures

| Picture | Find by |
|---|---|
| Wordmark on the opening pages (rendered by `scripts/render-title.py`) | `assets/farm/ui/opening/wordmark.webp` |
| Plot upgrade (script-drawn stand-in) | `assets/farm/ui/build/plot-upgrade.webp` |
