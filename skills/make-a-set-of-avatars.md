# Make a set of avatars that belong together

Several avatars in one style: a face for every agent of a team, a family of mascots, one character
with several expressions. Every method needs the `resourceId` of an Avatar Maker
(`rprp resource ls --all`, type `rightplace.avatar-maker.studio`).

## Agree on what they share

Settle this first, in one sentence to the person: what is the same for all (finish, background,
eyes, angle) and what differs (body shape and colour, one object that says who it is). Two things
that differ are enough to tell avatars apart in a list; five make them strangers.

| It should say | Use |
|---|---|
| Support, calls | `headset`, `headphones` |
| Writing, reading | `glasses` |
| In charge | `crown`, `top-hat` |
| Research, ideas | `antenna`, `wizard-hat` |
| Growth, new | `sprout`, `flower` |
| Playful | `propeller`, `party-hat`, `balloon` |

## Make them

One character, several versions: make the first with `createAvatar`, then the others from it. Only
`look` differs:

```json
{ "resourceId": "<id>", "from": "<first avatar's id>", "name": "Biscuit, asleep",
  "look": { "eyes": { "style": "sleepy" }, "mouth": { "style": "oh" } } }
```

A team: write the shared part once and pass it with every call, with the same `view` and
`background` for all:

```json
{ "resourceId": "<id>", "name": "Nora",
  "look": { "body": { "shape": "gumdrop", "color": "#7ce0c3", "finish": "clay", "pattern": "belly" },
            "eyes": { "style": "bead" }, "objects": [{ "part": "headset" }],
            "background": { "style": "plain", "color": "#efe9ff" }, "view": { "turn": -16, "tilt": 8 } } }
```

`look.objects` is the whole list: what you do not name there is not worn.

For agents use `makeAgentFace` with the same `look` and each one's `agentId`, then set the pictures
as the skill "Give an agent a face" says.

## Check the set

Export each with `exportImage` at 256 and look at them side by side before you say it is done: the
same size in the picture, the same angle, nobody mistaken for another.
