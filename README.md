# Avatar Maker (`@rightplace/avatar-maker`)

Round little 3D characters: choose a shape, colours, a face and objects, turn it, and save it as a
picture. An agent can do the same through the methods, and make itself or another agent a face.

One Resource is one folder:

```text
avatars/<id>.json   what an avatar is made of (the look), nothing drawn
pictures/           pictures made with exportImage and makeAgentFace
```

## How it draws

- Everything is made from formulas in `geom.rs` / `geom.ts`; there are no model or picture files.
  `backend/src/parts.json` is the one list of shapes, faces, objects and palettes, read by both sides.
- The page draws with three.js (`page/three/`). The backend draws the same meshes with the same
  light in Rust (`render.rs`), because an agent has no page open and a Wasm method has no WebGL.
- `backend/tests-data/golden.json` holds both to the same numbers. After a change of shapes:
  `WRITE_GOLDEN=1 cargo test golden` in `backend/`, then `pnpm test`.

To add an object, add it to `parts.json`: `p` is `blob`, `lathe`, `torus` or `tube`; the colours
`main`, `second` and `body` follow the avatar. Its own space has +Y away from the body and +Z to
the front.

## Own characters only

Shapes are plain round forms and must not be made to look like a known character. The random
avatars avoid the usual traps: feet and arms always have the body's own colour, and eyes are round,
never tall ovals.

## Develop

Independent product root of this repository, in the in-app layout.

```bash
pnpm install --ignore-workspace
```

```bash
pnpm typecheck && pnpm test
```

```bash
cd backend && cargo test --release
```

Contact sheets to look at: `SHEET=<folder> cargo test --release sheet`.
Build into the app: `rprp app build --dir .` (Dev mode).
