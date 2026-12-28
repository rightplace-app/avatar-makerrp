import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { Button } from "@rightplace/ui";
import type { Edit } from "./Editor.js";
import { KIT, type Look } from "./lib/look.js";
import { AvatarView, type ViewOf } from "./three/view.js";

const ANGLES: { label: string; turn: number }[] = [
  { label: "Front", turn: 0 },
  { label: "Three-quarter", turn: 32 },
  { label: "Side", turn: 90 },
  { label: "Back", turn: 180 },
];
const wrap = (degrees: number) => ((((degrees + 180) % 360) + 360) % 360) - 180;
const hold = (x: number, low: number, high: number) => Math.min(high, Math.max(low, x));

type Drag = { kind: "turn"; x: number; y: number; from: ViewOf; moved: boolean; over: string | null } | { kind: "object"; id: string; moved: boolean; from: { x: number; y: number } };

interface StageProps {
  look: Look;
  edit: Edit;
  picked: string | null;
  onPick: (id: string | null) => void;
  /** A right click on the avatar, and the object it was on. */
  onMenu: (x: number, y: number, object: string | null) => void;
}

/** The avatar itself: drag to turn it, scroll to come closer, drag an object along the body. */
export function Stage({ look, edit, picked, onPick, onMenu }: StageProps) {
  const box = useRef<HTMLDivElement>(null);
  const canvas = useRef<HTMLCanvasElement>(null);
  const view = useRef<AvatarView | null>(null);
  const drag = useRef<Drag | null>(null);
  const angle = useRef<ViewOf>(look.view);
  const frame = useRef(0);
  const [side, setSide] = useState(0);
  const [broken, setBroken] = useState(false);

  const draw = () => {
    cancelAnimationFrame(frame.current);
    frame.current = requestAnimationFrame(() => view.current?.draw(angle.current));
  };

  useLayoutEffect(() => {
    const room = box.current!;
    const fit = () => setSide(Math.floor(Math.max(0, Math.min(room.clientWidth, room.clientHeight))));
    const watch = new ResizeObserver(fit);
    watch.observe(room);
    fit();
    return () => watch.disconnect();
  }, []);

  useEffect(() => {
    try {
      view.current = new AvatarView(canvas.current!);
    } catch (error) {
      console.error("[avatar-maker] no 3D drawing:", error);
      setBroken(true);
    }
    return () => {
      cancelAnimationFrame(frame.current);
      view.current?.dispose();
      view.current = null;
    };
  }, []);

  useEffect(() => {
    if (!side) return;
    view.current?.size(Math.min(2048, Math.round(side * Math.min(2, window.devicePixelRatio || 1))));
    draw();
  }, [side]);

  // Shapes are built again only when something other than the angle changed.
  const { view: at, ...made } = look;
  const shape = JSON.stringify(made);
  useEffect(() => {
    view.current?.setLook(look);
    draw();
  }, [shape]);
  useEffect(() => {
    angle.current = at;
    draw();
  }, [at.turn, at.tilt, at.zoom]);
  useEffect(() => {
    view.current?.setMark(picked ? `object:${picked}` : null);
    draw();
  }, [picked, shape]);

  const place = (event: { clientX: number; clientY: number }): [number, number] => {
    const r = canvas.current!.getBoundingClientRect();
    return [((event.clientX - r.left) / r.width) * 2 - 1, 1 - ((event.clientY - r.top) / r.height) * 2];
  };
  const keepAngle = (next: ViewOf, tag: string) => {
    angle.current = next;
    draw();
    edit((old) => ({ ...old, view: { turn: Math.round(next.turn * 10) / 10, tilt: Math.round(next.tilt * 10) / 10, zoom: Math.round(next.zoom * 1000) / 1000 } }), tag);
  };

  // React's own wheel listener is passive and could not stop the page from scrolling.
  const wheel = useRef<(event: WheelEvent) => void>(() => {});
  wheel.current = (event) => {
    event.preventDefault();
    keepAngle({ ...angle.current, zoom: hold(angle.current.zoom * Math.exp(-event.deltaY * 0.0015), 0.5, 3) }, "zoom");
  };
  useEffect(() => {
    const target = canvas.current!;
    const on = (event: WheelEvent) => wheel.current(event);
    target.addEventListener("wheel", on, { passive: false });
    return () => target.removeEventListener("wheel", on);
  }, []);

  const objectOf = (owner: string | undefined) => (owner?.startsWith("object:") ? owner.slice(7) : null);
  return (
    <section className="avm-stage" aria-label="Avatar">
      <div className="avm-stage__room" ref={box}>
        {broken && <p className="avm-empty">This computer cannot draw in 3D here. Export and the agents' methods still work.</p>}
        <canvas
          ref={canvas}
          className={`avm-stage__canvas${look.background.style === "none" ? " avm-stage__canvas--clear" : ""}`}
          style={{ width: side, height: side, display: broken ? "none" : undefined }}
          onContextMenu={(event) => {
            event.preventDefault();
            drag.current = null;
            onMenu(event.clientX, event.clientY, objectOf(view.current?.pick(...place(event))?.owner));
          }}
          onPointerDown={(event) => {
            // The other buttons, and Control with the main one, open the menu.
            if (event.button !== 0 || event.ctrlKey) return;
            event.currentTarget.setPointerCapture(event.pointerId);
            const over = objectOf(view.current?.pick(...place(event))?.owner);
            const object = over === null ? undefined : look.objects.find((o) => o.id === over);
            if (object && over === picked && !KIT.objects[object.part]?.wear) drag.current = { kind: "object", id: object.id, moved: false, from: { x: event.clientX, y: event.clientY } };
            else drag.current = { kind: "turn", x: event.clientX, y: event.clientY, from: angle.current, moved: false, over };
          }}
          onPointerMove={(event) => {
            const held = drag.current;
            if (!held) return;
            if (held.kind === "turn") {
              const [dx, dy] = [event.clientX - held.x, event.clientY - held.y];
              if (!held.moved && Math.hypot(dx, dy) < 4) return;
              held.moved = true;
              angle.current = { ...held.from, turn: wrap(held.from.turn + dx * 0.5), tilt: hold(held.from.tilt + dy * 0.4, -80, 80) };
              draw();
            } else {
              if (!held.moved && Math.hypot(event.clientX - held.from.x, event.clientY - held.from.y) < 4) return;
              held.moved = true;
              const hit = view.current?.pick(...place(event), (owner) => owner === "body");
              if (!hit) return;
              const to: [number, number] = [Math.round(hit.at[0] * 10) / 10, Math.round(hit.at[1] * 10) / 10];
              edit((old) => ({ ...old, objects: old.objects.map((object) => (object.id === held.id ? { ...object, at: to } : object)) }), `move:${held.id}`);
            }
          }}
          onPointerUp={() => {
            const held = drag.current;
            drag.current = null;
            if (held?.kind !== "turn") return;
            if (held.moved) keepAngle(angle.current, "");
            else onPick(held.over);
          }}
          onPointerCancel={() => { drag.current = null; }}
        />
      </div>
      <div className="avm-stage__angles" role="group" aria-label="Angle">
        {ANGLES.map(({ label, turn }) => (
          <Button key={label} variant="ghost" onClick={() => keepAngle({ ...angle.current, turn, tilt: 8 }, "")}>{label}</Button>
        ))}
        <Button variant="ghost" disabled={look.view.zoom === 1} onClick={() => keepAngle({ ...angle.current, zoom: 1 }, "")}>Whole avatar</Button>
      </div>
    </section>
  );
}
