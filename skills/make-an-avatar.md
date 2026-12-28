# Make or change a 3D avatar and save it as a picture

An avatar is a look: a shape, colours, a face, objects on it and the angle it is seen from.
Every method needs the `resourceId` of an Avatar Maker (`rprp resource ls --all`, type
`rightplace.avatar-maker.studio`).

## When the person hands you one

A line such as `“Biscuit” (rpid:ab12cd34, read it with …)` is an avatar copied with Copy context.
`rprp context rpid:ab12cd34` names it: the reference of type `avatar` has its `id` (the
`avatarId`) and its `resourceId`. Read it with `getAvatar` and work on that one; do not make a new
one unless asked.

## Make one

`createAvatar` throws the dice for everything you do not say:

```json
{ "resourceId": "<id>", "name": "Biscuit",
  "look": { "body": { "shape": "gumdrop", "color": "#ffd166", "finish": "gloss" },
            "eyes": { "style": "sparkle" }, "objects": [{ "part": "beanie", "color": "#3a86ff" }] } }
```

`listParts` names every shape, pattern, finish, face and object. A wrong name is refused with the
list of the right ones. Colours are `#rrggbb`; translate "blue" yourself. An object's colour can be
`"body"`.

## Change one

`updateAvatar` with `avatarId` and only what should differ. `look.objects` replaces all objects, so
for a single one use:

- `addObjects: [{ "part": "star", "at": [35, 45] }]`
- `removeObjects: ["top-hat"]` (a part name or an object's id)

`at` is a place on the body in degrees, `[around, up]`: `[0, 0]` the middle of the front, `[90, 0]`
the right of the picture, `[0, 90]` the top. Leave it out for the usual place. Worn things (glasses,
headphones, scarf) always sit where they belong.

## Turn it and save a picture

`exportImage` with `avatarId`, `size` (32 to 2048), `format` (`png` or `jpeg`), `transparent`, and
`view: { "turn": 35, "tilt": 8, "zoom": 1 }`. `turn` 0 looks straight ahead, 90 is the side, 180
the back; `zoom` 1.6 is a close-up of the face. It returns `projectId` and
`path`, a path inside that project's folder (`folderPath` of `rprp project get <projectId>`); the
avatar itself keeps its own angle. Look at the file before you say that it is right.

For an agent's own profile picture use the skill "Give an agent a face".

## When a call is refused

`folder_not_open`: RightPlace has not opened the folder for this Applet yet, for example right after
an update. Nothing was changed. Wait a few seconds and make the same call again. If it stays, tell
the person, and do not make a second Avatar Maker to get around it: the avatars are in this one.
