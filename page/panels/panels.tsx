import { Button, SegmentedToggle } from "@rightplace/ui";
import { Trash2 } from "lucide-react";
import type { Edit } from "../Editor.js";
import { KIT, newObject, type Look, type WornObject } from "../lib/look.js";
import { ColorField, Group, Slider, Tiles, type Tile } from "./controls.js";

interface PanelProps { look: Look; edit: Edit; picked: string | null; onPick: (id: string | null) => void }

/** The avatar on a tile: no ground, seen a little from the side. */
const bare = (look: Look, change: Partial<Look>, zoom = 1): Look => ({ ...look, objects: [], ...change, background: { ...look.background, style: "none" }, view: { turn: -14, tilt: 6, zoom } });
const tiles = (from: Record<string, { label: string } | string>, look: (id: string) => Look): Tile[] =>
  Object.entries(from).map(([id, part]) => ({ id, label: typeof part === "string" ? part : part.label, look: look(id) }));
const options = (from: Record<string, string>) => Object.entries(from).map(([value, label]) => ({ value, label }));

export function BodyPanel({ look, edit }: PanelProps) {
  const { body } = look;
  const set = (change: Partial<Look["body"]>, tag?: string) => edit((old) => ({ ...old, body: { ...old.body, ...change } }), tag);
  const plainFace: Partial<Look> = { arms: "none", feet: "none" };
  return (
    <>
      <Group label="Shape"><Tiles label="Shape" value={body.shape} tiles={tiles(KIT.bodies, (shape) => bare(look, { ...plainFace, body: { ...body, shape } }))} onChoose={(shape) => set({ shape })} /></Group>
      <Group label="Colour">
        <ColorField label="Main" value={body.color} onChange={(color) => set({ color }, "body.color")} />
        <Tiles label="Pattern" value={body.pattern} tiles={tiles(KIT.patterns, (pattern) => bare(look, { ...plainFace, body: { ...body, pattern } }))} onChoose={(pattern) => set({ pattern })} />
        {body.pattern !== "plain" && <ColorField label="Second" value={body.color2} onChange={(color2) => set({ color2 }, "body.color2")} />}
        <SegmentedToggle full aria-label="Finish" value={body.finish} onChange={(finish) => set({ finish })} options={options(KIT.finishes)} />
      </Group>
      <Group label="Size">
        <Slider label="Width" min={0.7} max={1.4} value={body.width} onChange={(width) => set({ width }, "body.width")} />
        <Slider label="Height" min={0.7} max={1.4} value={body.height} onChange={(height) => set({ height }, "body.height")} />
      </Group>
      <Group label="Arms"><Tiles label="Arms" value={look.arms} tiles={tiles(KIT.arms, (arms) => bare(look, { arms }))} onChoose={(arms) => edit((old) => ({ ...old, arms }))} /></Group>
      <Group label="Feet"><Tiles label="Feet" value={look.feet} tiles={tiles(KIT.feet, (feet) => bare(look, { feet }))} onChoose={(feet) => edit((old) => ({ ...old, feet }))} /></Group>
    </>
  );
}

export function FacePanel({ look, edit }: PanelProps) {
  const { eyes, mouth, cheeks } = look;
  const setEyes = (change: Partial<Look["eyes"]>, tag?: string) => edit((old) => ({ ...old, eyes: { ...old.eyes, ...change } }), tag);
  const setMouth = (change: Partial<Look["mouth"]>, tag?: string) => edit((old) => ({ ...old, mouth: { ...old.mouth, ...change } }), tag);
  const close = (change: Partial<Look>) => ({ ...bare(look, { arms: "none", feet: "none", ...change }, 1.5), view: { turn: 0, tilt: 2, zoom: 1.5 } });
  return (
    <>
      <Group label="Eyes">
        <Tiles label="Eyes" value={eyes.style} tiles={tiles(KIT.eyes, (style) => close({ eyes: { ...eyes, style } }))} onChoose={(style) => setEyes({ style })} />
        {eyes.style !== "none" && (
          <>
            <Slider label="Size" min={0.5} max={1.8} value={eyes.size} onChange={(size) => setEyes({ size }, "eyes.size")} />
            {eyes.style !== "one" && <Slider label="Apart" min={0.5} max={1.7} value={eyes.gap} onChange={(gap) => setEyes({ gap }, "eyes.gap")} />}
            <Slider label="Height" min={-1} max={1} value={eyes.height} onChange={(height) => setEyes({ height }, "eyes.height")} />
            <ColorField label="Colour" value={eyes.color} onChange={(color) => setEyes({ color }, "eyes.color")} />
            {eyes.style === "one" && <ColorField label="Iris" value={eyes.color2} onChange={(color2) => setEyes({ color2 }, "eyes.color2")} />}
          </>
        )}
      </Group>
      <Group label="Mouth">
        <Tiles label="Mouth" value={mouth.style} tiles={tiles(KIT.mouths, (style) => close({ mouth: { ...mouth, style } }))} onChoose={(style) => setMouth({ style })} />
        {mouth.style !== "none" && <Slider label="Size" min={0.5} max={2} value={mouth.size} onChange={(size) => setMouth({ size }, "mouth.size")} />}
      </Group>
      <Group label="Cheeks">
        <Tiles label="Cheeks" value={cheeks.style} tiles={tiles(KIT.cheeks, (style) => close({ cheeks: { ...cheeks, style } }))} onChoose={(style) => edit((old) => ({ ...old, cheeks: { ...old.cheeks, style } }))} />
        {cheeks.style === "blush" && <ColorField label="Colour" value={cheeks.color} onChange={(color) => edit((old) => ({ ...old, cheeks: { ...old.cheeks, color } }), "cheeks.color")} />}
      </Group>
    </>
  );
}

export function ObjectsPanel({ look, edit, picked, onPick, onRemove }: PanelProps & { onRemove: (id: string) => void }) {
  const object = look.objects.find((o) => o.id === picked);
  const add = (part: string) => {
    const made = newObject(look, part);
    edit((old) => ({ ...old, objects: [...old.objects, made] }));
    onPick(made.id);
  };
  const full = look.objects.length >= 24;
  return (
    <>
      {look.objects.length > 0 && (
        <Group label="On the avatar">
          <div className="avm-worn">
            {look.objects.map((o) => (
              <Button key={o.id} variant={o.id === picked ? "default" : "outline"} aria-pressed={o.id === picked} onClick={() => onPick(o.id === picked ? null : o.id)}>{KIT.objects[o.part]?.label ?? o.part}</Button>
            ))}
          </div>
          {object && <ObjectFields key={object.id} object={object} look={look} edit={edit} onRemove={onRemove} />}
        </Group>
      )}
      {full && <p className="avm-hint">An avatar wears at most 24 objects.</p>}
      {!full && Object.entries(KIT.groups).map(([group, label]) => (
        <Group key={group} label={label}>
          <Tiles
            label={label} onChoose={add}
            tiles={Object.entries(KIT.objects).filter(([, part]) => part.group === group).map(([id, part]) => ({
              id, label: part.label, look: { ...bare(look, { objects: [newObject({ ...look, objects: [] }, id)], arms: "none", feet: "none" }), view: { turn: group === "back" ? -150 : -16, tilt: 8, zoom: 1 } },
            }))}
          />
        </Group>
      ))}
    </>
  );
}

function ObjectFields({ object, look, edit, onRemove }: { object: WornObject; look: Look; edit: Edit; onRemove: (id: string) => void }) {
  const part = KIT.objects[object.part];
  const set = (change: Partial<WornObject>, tag: string) =>
    edit((old) => ({ ...old, objects: old.objects.map((o) => (o.id === object.id ? { ...o, ...change } : o)) }), `${tag}:${object.id}`);
  const body = { value: "body", label: "The body's colour", color: look.body.color };
  const second = part?.prims.some((prim) => prim.c === "second") === true;
  return (
    <div className="avm-worn__fields">
      <ColorField label="Colour" value={object.color} extra={body} onChange={(color) => set({ color }, "color")} />
      {second && <ColorField label="Second colour" value={object.color2} extra={body} onChange={(color2) => set({ color2 }, "color2")} />}
      <Slider label="Size" min={0.3} max={2.5} value={object.size} onChange={(size) => set({ size }, "size")} />
      {!part?.wear && (
        <>
          <Slider label="Turn" min={-180} max={180} step={1} value={object.spin} onChange={(spin) => set({ spin }, "spin")} />
          <p className="avm-hint">Drag it on the avatar to move it.</p>
        </>
      )}
      <div className="avm-worn__remove"><Button variant="ghost" onClick={() => onRemove(object.id)}><Trash2 /> Remove</Button></div>
    </div>
  );
}

export function BackgroundPanel({ look, edit }: PanelProps) {
  const { background } = look;
  const set = (change: Partial<Look["background"]>, tag?: string) => edit((old) => ({ ...old, background: { ...old.background, ...change } }), tag);
  return (
    <Group label="Background">
      <SegmentedToggle full aria-label="Background" value={background.style} onChange={(style) => set({ style })} options={options(KIT.backgrounds)} />
      {background.style !== "none" && <ColorField label={background.style === "fade" ? "Top" : "Colour"} value={background.color} onChange={(color) => set({ color }, "background.color")} />}
      {background.style === "fade" && <ColorField label="Bottom" value={background.color2} onChange={(color2) => set({ color2 }, "background.color2")} />}
    </Group>
  );
}
