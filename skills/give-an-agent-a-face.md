# Give an agent a face

Makes one agent a 3D character of its own and sets it as the picture RightPlace shows for it.
"Agent" is one conversation, such as yours.

## Steps

1. **Find the folder.** `rprp resource ls --all` shows Resources of the type
   `rightplace.avatar-maker.studio`. If there is none, ask the person which project it should be
   in, then add an Avatar Maker there.
2. **Make the face.** Call `@rightplace/avatar-maker.makeAgentFace` with `{ "resourceId": "<id>" }`.
   Without `agentId` it is your own face. For another agent pass its `id` from
   `rprp connections agents --json` as `agentId`.
3. **Set it.** Run the command the answer gives in `set`. The picture shows at once wherever
   RightPlace names the agent.

## Several agents

One call: `@rightplace/avatar-maker.makeAgentFaces` with `{ "resourceId": "<id>", "agentIds": [...] }`
(up to 20). No two get the same shape or colour while there are ones left. Then run each face's `set`.

## Good to know

- The first face comes from the agent's id. In a folder where another agent already has that shape
  or colour, it gets a different one.
- `"again": true` throws the dice once more. The agent keeps one avatar; it only looks different.
- `look` sets what the person asked for and leaves the rest to chance, for example
  `{ "look": { "body": { "color": "#59c9a5" }, "objects": [{ "part": "headset" }] } }`.
- `picture` is 128 x 128 and small enough for RightPlace. `largePicture` is 512 x 512, to look at
  or to use elsewhere.
- To take a picture away: `rprp connections picture <agent> --remove`.
- Set the picture of another agent only when the person asked for it.
- `folder_not_open` means that RightPlace has not opened the folder yet. Nothing was changed: make the
  same call again after a few seconds.
