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
3. **Set it.** The answer gives `projectId` and `picture`, a path inside that project's folder. The
   folder is `folderPath` of `rprp project get <projectId>`. Put them together:
   `rprp connections picture <agentId> "<folderPath>/<picture>"`. The picture shows at once wherever
   RightPlace names the agent.

## Good to know

- The first face comes from the agent's id: the same agent gets the same face in every folder.
- `"again": true` throws the dice once more. The agent keeps one avatar; it only looks different.
- `look` sets what the person asked for and leaves the rest to chance, for example
  `{ "look": { "body": { "color": "#59c9a5" }, "objects": [{ "part": "headset" }] } }`.
- `picture` is 128 x 128 and small enough for RightPlace. `largePicture` is 512 x 512, to look at
  or to use elsewhere.
- For several agents call it once for each, then set each picture.
- To take a picture away: `rprp connections picture <agent> --remove`.
- Set the picture of another agent only when the person asked for it.
- `folder_not_open` means that RightPlace has not opened the folder yet. Nothing was changed: make the
  same call again after a few seconds.
