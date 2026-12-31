# Character models

People, their armor and their weapons as plain glTF 2.0 models, free for anyone to use for
anything. They're the player characters and townsfolk of
[WanderDelve](https://github.com/wanderdelve/wander_delve), and this is where they're made from.

- Three bodies, `broad`, `even` and `curved`, low-poly and flat-colored, rigged on one skeleton
  with 76 clips.
- Each body has its features as options: 17 hairstyles, beards, expressions, ears, noses, tusks,
  muzzles, horns, tails, wings, face marks, jewelry, and bone, rotting, stitched or stone
  flesh. Its shape keys cover height, build, limbs, face and more.
- Origins are presets on the bodies: human, elf, dwarf, gnome and halfling, each a range for the
  sliders and the features its people have.
- 72 armor pieces: a head, shoulders, chest, hands, legs and feet piece in cloth, leather, chain
  and plate for each body, each fine, tattered or savage. A piece follows its body's shape keys
  and bones, so it fits whatever the sliders say.
- 17 weapons and off-hand items, each fine, crude or savage, with where each is held and put
  away.
- Units are meters, +y up, facing +z. A body stands 1.83 m tall before its height slider.
- All of it is CC0: no rights reserved. See [LICENSE](LICENSE) and [CREDITS.md](CREDITS.md).

## Looking at them

Open the viewer at <https://nevinera.github.io/character-models/>, or serve this folder and open
`index.html`:

```sh
python3 -m http.server
```

It needs a server, since it reads `manifest.json`. Pick a body type and an origin, dress it,
hand it something, and change its features, colors and shape.

## What's here

- `manifest.json` lists every file, with its kind (`body`, `piece` or `weapon`) and, for a
  piece, its body, slot and type.
- `bodies/<body>.glb` is a body, and `bodies/<people>-<body>.glb` one of a people such as orcs,
  offering only what they wear. `pieces/<body>/<slot>-<type>.glb` is an armor piece made for it,
  and `weapons/<kind>.glb` a weapon. The `.json` beside each holds what glTF has no place for.
  [FORMAT.md](FORMAT.md) says how they're laid out and how they go together.
- `builder/` is the builder that makes them.
- `index.html` is the viewer.

Any tool that reads glTF opens the models: Blender, three.js, Babylon.js, Godot and others. To
dress a body, load a piece beside it and bind the piece's meshes to the body's bones by name.

## Changing them

The models are the authority. Edit one in any tool, keeping the conventions in
[FORMAT.md](FORMAT.md), and the game's import reads it back. WanderDelve builds its packages
from these files with `wanderdelve-render import <this folder> --out <assets folder>`.

## Making them again

The models are made by the builder in [`builder/`](builder), a Rust crate used only to make
them: a game reads the models, not the builder. It builds on `wanderdelve-models`, the reader
WanderDelve draws them with. To write them again, over any changes made by hand:

```sh
cd builder
cargo run --release -- <stock-models folder> <origins folder> ..
```

The stock-models package gives the bodies and clips, and the origins folder the origin records,
stock-gameplay's `records/origins`.

`cargo test` in `builder/` checks that each body, feature, piece of armor and weapon is built as the old client built it, and its
model files read back by `wanderdelve-models` put it together as built. The
fixtures in `builder/testdata` are the old client's bodies and what it made of them.
