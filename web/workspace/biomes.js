// What grows and lives in each biome. To add one, give it tiles: how common each is, what
// may sit beside it, its colour on the map, and the models (flora or fauna) a cell of it may
// hold. Models are paths under assets/farm without .glb; '' leaves the cell bare.
// `meadow` is open ground. `water` is the sea: weight 0, so only the coastline places it.

const meadow = (weight, near, models = [['', 1]]) =>
  ({ weight, near: ['meadow', ...near], models });

export const terrain = {
  tallgrass: ['Tall grass', '#617a45', 'Unmown grass that softens the edge of open ground.'],
  flowers: ['Wildflowers', '#8d8a52', 'Drifts of bloom within the longer grass.'],
  rocks: ['Rocks', '#8b877a', 'Boulders and flat stones.'],
  fern: ['Undergrowth', '#4b6b45', 'Ferns and mushrooms between meadow and thicket.'],
  thicket: ['Thicket', '#3f5c36', 'Berry bushes that ring the woods.'],
  woods: ['Woods', '#2f4a30', 'Trees, only ever behind a thicket or undergrowth.'],
  reeds: ['Reed bed', '#77804f', 'The only ground that may touch a pond.'],
  pond: ['Pond', '#4d7d78', 'Still water with lilies and fish.'],
  dune: ['Dune grass', '#a59e6c', 'Grass thinning into the beach.'],
  sand: ['Sand', '#d3bd8c', 'Every stretch of coast is a beach.'],
};

export const biomes = {
  farm: { name: 'Orchard farm' },
  grassland: {
    name: 'Grassland',
    tiles: {
      meadow: meadow(10, ['tallgrass', 'flowers', 'rocks'], [['', 14], ['flora/tuft', 2]]),
      tallgrass: { weight: 6, near: ['tallgrass', 'flowers', 'rocks'],
        models: [['flora/tuft', 3], ['flora/seed-grass', 3], ['', 2]] },
      flowers: { weight: 4, near: ['flowers'],
        models: [['flora/daisy', 2], ['flora/poppy', 2], ['flora/buttercup', 2], ['flora/bluebell', 1],
          ['flora/lavender', 1], ['flora/foxglove', 1], ['flora/sunflower', 1]] },
      rocks: { weight: 1, near: [], models: [['flora/boulder', 1], ['flora/flat-rock', 2], ['flora/pebbles', 2]] },
    },
  },
  forest: {
    name: 'Woodland',
    tiles: {
      meadow: meadow(5, ['fern'], [['', 10], ['flora/tuft', 1]]),
      fern: { weight: 4, near: ['fern', 'thicket', 'woods'],
        models: [['flora/fern', 6], ['flora/toadstools', 1], ['flora/porcini', 1], ['flora/chanterelles', 1],
          ['flora/morels', 1], ['world/stump', 1], ['world/log', 1]] },
      thicket: { weight: 3, near: ['thicket', 'woods'],
        models: [['flora/berry-bush', 2], ['flora/blackberry-bush', 2], ['flora/blueberry-bush', 1],
          ['flora/raspberry-bush', 1], ['flora/bloom-bush', 1]] },
      woods: { weight: 4, near: ['woods'], models: [['apple-tree', 1], ['pear-tree', 1]] },
    },
  },
  wetland: {
    name: 'Wetland',
    tiles: {
      meadow: meadow(6, ['flowers'], [['', 8], ['flora/tuft', 1]]),
      flowers: { weight: 2, near: ['flowers', 'reeds'],
        models: [['flora/buttercup', 2], ['flora/bluebell', 2], ['flora/foxglove', 1]] },
      reeds: { weight: 6, near: ['meadow', 'reeds', 'pond'],
        models: [['world/reeds', 4], ['flora/seed-grass', 2], ['', 1]] },
      pond: { weight: 8, near: ['pond'],
        models: [['', 6], ['world/lilies', 3], ['catch/koi', 1], ['catch/tilapia', 1], ['catch/catfish', 1]] },
    },
  },
  coast: {
    name: 'Coast',
    tiles: {
      meadow: meadow(8, ['dune'], [['', 8], ['flora/tuft', 1], ['flora/daisy', 1]]),
      dune: { weight: 3, near: ['dune', 'sand'],
        models: [['flora/seed-grass', 4], ['flora/pebbles', 1], ['', 2]] },
      sand: { weight: 3, near: ['sand', 'water'],
        models: [['', 14], ['reef/find-shell', 2], ['reef/starfish', 1], ['reef/crab', 1], ['reef/turtle', 1],
          ['world/driftwood', 1], ['world/sea-rock-a', 1]] },
      water: { weight: 0, near: ['water'], models: [['', 1]] },
    },
  },
};
