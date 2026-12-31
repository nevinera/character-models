# How the models are laid out

Every model is a binary glTF 2.0 file (`.glb`) that follows the spec, so any glTF tool reads it.
A few conventions on top of the spec carry what a game needs to dress, repaint and reshape a
person. A tool that doesn't know them still shows each file correctly, plain.

## Units and rest pose

- Meters, +y up, the person facing +z.
- Bone `i` is node `i`, and the skin lists the bones in node order. Every body and piece has the
  same skeleton, with the same bone names in the same order.
- Bones rest unturned, each at its place against its parent's, arms down. The clips stand the
  body as it's meant to look.

## Bodies, pieces and weapons

- **A body** is in regions, each a mesh: `body`, `chest`, `hands`, `legs`, `feet`, `head`,
  `shoulders`, `mouth`. Plain, it wears a shirt and trousers.
- **A piece** is made for one body. It shows one mesh, `<slot>-<type>`, worn in place of the
  regions its `.json` lists under `replaces`, and it takes away the body's options its `covers`
  names: a helm covers the hair. Bind its meshes to the body's bones by name.
- **A weapon** has one bone, `weapon`, at its grip, the weapon along +y from it. Its `.json`
  says where it goes on a body under `game.places`: for each hand it can be held in (`main`,
  `off`), `inHand` and `away`, each a `bone`, a place on it `at` in meters, and a `turn`, a
  quaternion `[x, y, z, w]`. Put the weapon's grip at `at` in the bone's rest frame, turned by
  `turn`. The places are for a body at its plain 1.83 m; scale `at` by the body's height over
  that.

## Options

An option is a mesh named `<part>|<key>=<value>`, left out of the scene. Each `.json` lists them
under `game.options`, in order, each with:

- `key` and `value`, such as `hair` `long`, or for a piece `style` `tattered`.
- `parts`: the meshes it shows.
- `hides`: the meshes it shows them in place of.
- `covers`, on a head piece: options it takes away.

To put a person together, start with the meshes in the scene. Go through the options in order,
and for each one picked, take away what it `hides` and show its `parts`, each in place of the
mesh of the part before the `|`. Then put on each piece in place of what it `replaces`, and last
take away everything a piece `covers`.

An option whose key joins two, such as `expression+lips` `smile+full`, is picked when both are.
It's a mouth with that expression and those lips, which a smile alone or full lips alone don't
make together.

## Shading

Normals are the game's: smooth where faces meet at under 60°, hard at sharper edges. The game
can also draw people faceted, every face flat; a tool's flat shading shows that look.

## Paint

- **A material per area.** An area is a part of the coloring: `skin`, `hair`, `eyes`,
  `otherEye`, `primary`, `secondary`, `trousers`, `horn`, `metal`, and on a piece
  `armor:<slot>:main` and `armor:<slot>:trim`; on a weapon `steel`, `wood`, `metal` and
  `paint`. A material's extras hold its `area` and its brightest `tone` on the model.
- **Tones in the vertex colors.** `COLOR_0` is a grey: each corner's tone as a share of its
  material's tone, in linear light. A face's color is its material's color times that grey.
- To repaint an area, set its materials' color to the new color times their `tone`, in sRGB.
- `trousers` are the leg piece's main color where one's worn, and `secondary` where not.
- **The `fixed` material** is white. Faces built in a color of their own use it, with their
  color in `COLOR_0`.
- Worn materials, of tattered or savage pieces and crude or savage weapons, have a `wear` in
  their extras: how the game roughens them.
- Chain mail's corners carry how much its rings show, in the `_MAIL` attribute. The game's
  shader draws them; other tools ignore it.

## Shapes

- Sliders are morph targets named `<slider>_lo` and `<slider>_hi`: the move from the plain
  setting to 0 and to 1. Each mesh names its targets in its extras under `targetNames`. Each
  slider's plain setting is under `game.sliders`; a setting `v` below the plain `p` weighs
  `_lo` at `(p - v) / p`, and above it weighs `_hi` at `(v - p) / (1 - p)`.
- Sliders move bones too. `game.joints` holds, for each target, each bone's move in meters at
  full weight. A bone goes to its rest place plus the weighted sum of its moves.
- Height is a slider of its own. Its 0 and 1 are the heights under `game.heights`. Scale the
  person by the height wanted over the body's `height`, then put on the `height` targets and
  their bone moves at full size: they hold what scaling evenly leaves out.

## Origins

A body's `.json` holds the origins under `origins`, each a `name` and a `look`: a range
`[least, most]` for each slider it sets, its height in meters, and for a feature the values its
people have. A person of that origin has settings in those ranges.

## Creature presets

A body's `.json` also holds every creature drawn on a person's body under `presets`, by name,
the same in each body: an orc, a cultist, a lich. Each has a `look`, like an origin's, and the
`colorations` and `patterns` that paint it, as WanderDelve's body files have them
([body.schema.json](https://github.com/wanderdelve/wander_delve/blob/main/schema/body.schema.json)).
Heights are in meters, and a `bodyType` names the bodies it's drawn on: `broad`, `even` or
`curved`.

## Peoples

Each people has bodies of its own, offering only what its creatures wear, so no file carries every
people's options. The plain people's are `bodies/<body>.glb`, and they offer every option players
pick from. Another people's are `bodies/<people>-<body>.glb`, its `.json` naming its `people` and
the `pieces` it wears, `<slot>-<type>`. Every people wears the plain people's pieces: a people's
skeleton is the plain one, with any tail or wing bones after it.

## Clips

The plain people's bodies carry the clips as glTF animations, sampled 30 times a second. They turn bones and
move the pelvis. A piece has none: it follows the body's bones. The clips are made for empty
hands; the game turns the hands to hold things.

## The `.json` beside each model

```json
{
  "name": "even",
  "family": "person",
  "kind": "body",
  "file": "even.glb",
  "license": "CC0-1.0",
  "credits": [{"what": "shape and paint", "by": "WanderDelve's character builder"}],
  "height": 1.8288,
  "colorations": ["plain"],
  "origins": {"dwarf": {"name": "Dwarf", "look": {"height": [1.2192, 1.4021], "build": [0.6, 1]}}},
  "presets": {"orc": {"look": {"build": [0.65, 0.9], "jaw": [0.7, 1]}, "colorations": [], "patterns": {}}},
  "game": {}
}
```

- `height` is in meters.
- Another people's body names its `people` and the `pieces` it wears.
- A piece's names its `body`, `slot`, `type`, `styles`, `replaces` and `covers`. A weapon's
  names its `type`, `styles` and the `hands` it can be held in.
- `game` holds what WanderDelve needs besides: the sliders, paints, options, bone moves, and each
  clip's ground speed (`speed`, in feet a second for a body 6 ft tall).
