import { useCallback, useEffect, useRef, useState } from "react";
import { Button, Input, ResizeHandle, SegmentedToggle, useResize, useToast, type ContextMenuItem, type ContextMenuState } from "@rightplace/ui";
import { useAppletUiState, type AppletCtx } from "@rightplace/applet-sdk/v2";
import { Dices, Download, Redo2, Trash2, Undo2 } from "lucide-react";
import { messageOf, type Api } from "./api.js";
import { ExportModal } from "./ExportModal.js";
import { KIT, type Avatar, type Look } from "./lib/look.js";
import { BackgroundPanel, BodyPanel, FacePanel, ObjectsPanel } from "./panels/panels.js";
import { Stage } from "./Stage.js";

/** Change the look. Changes with one `tag` right after another are one step to undo. */
export type Edit = (change: (look: Look) => Look, tag?: string) => void;

type Panel = "body" | "face" | "objects" | "background";
const PANELS: { value: Panel; label: string }[] = [
  { value: "body", label: "Body" },
  { value: "face", label: "Face" },
  { value: "objects", label: "Objects" },
  { value: "background", label: "Scene" },
];
const SAVE_AFTER_MS = 500;
const SAVE_AGAIN_MS = 10_000;
/** The panel starts at its smallest. */
const PANEL_MIN = 312;
const PANEL_MAX = 640;
const ONE_STEP_MS = 700;

interface EditorProps { ctx: AppletCtx; api: Api; avatar: Avatar; menuFor: (avatar: Avatar, more: ContextMenuItem[]) => ContextMenuItem[]; onMenu: (menu: ContextMenuState) => void }

export function Editor({ ctx, api, avatar, menuFor, onMenu }: EditorProps) {
  const toast = useToast();
  const [look, setLook] = useState(avatar.look);
  const [name, setName] = useState(avatar.name);
  const [picked, setPicked] = useState<string | null>(null);
  const [exporting, setExporting] = useState(false);
  const [panel, setPanel] = useAppletUiState<Panel>(ctx, `avatar-maker:${ctx.resourceId}:panel`, "body");
  const [width, setWidth] = useAppletUiState(ctx, "avatar-maker:panel-width", PANEL_MIN);
  const panelSize = useResize({ size: width, defaultSize: PANEL_MIN, min: PANEL_MIN, max: PANEL_MAX, edge: "left", onResizeEnd: setWidth });
  const [past, setPast] = useState<Look[]>([]);
  const [future, setFuture] = useState<Look[]>([]);

  const now = useRef(look);
  now.current = look;
  const last = useRef({ tag: "", at: 0 });
  const waiting = useRef<{ name?: string; look?: Look } | null>(null);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const saving = useRef<Promise<void>>(Promise.resolve());
  const seen = useRef(avatar.updatedAt);

  const flushRef = useRef<() => Promise<void>>(() => Promise.resolve());
  const flush = useCallback((): Promise<void> => {
    if (timer.current) clearTimeout(timer.current);
    timer.current = null;
    const change = waiting.current;
    waiting.current = null;
    if (change) {
      saving.current = saving.current.then(async () => {
        try {
          seen.current = Math.max(seen.current, (await api.update(avatar.id, change)).updatedAt);
        } catch (error) {
          // Keep what was not saved, and try it again: by itself, with the next change, or on leaving.
          waiting.current = { ...change, ...waiting.current };
          timer.current ??= setTimeout(() => void flushRef.current(), SAVE_AGAIN_MS);
          toast({ title: "The avatar was not saved", message: messageOf(error), severity: "error" });
        }
      });
    }
    return saving.current;
  }, [api, avatar.id, toast]);
  const save = useCallback((change: { name?: string; look?: Look }) => {
    waiting.current = { ...waiting.current, ...change };
    if (timer.current) clearTimeout(timer.current);
    timer.current = setTimeout(() => void flush(), SAVE_AFTER_MS);
  }, [flush]);
  flushRef.current = flush;
  useEffect(() => () => void flushRef.current(), []);

  // An agent changed it: show that, unless something typed here is not saved yet.
  useEffect(() => {
    if (avatar.updatedAt <= seen.current || waiting.current) return;
    seen.current = avatar.updatedAt;
    setLook(avatar.look);
    setName(avatar.name);
  }, [avatar]);

  const edit: Edit = useCallback((change, tag = "") => {
    const before = now.current;
    const next = change(before);
    const time = Date.now();
    if (!tag || last.current.tag !== tag || time - last.current.at > ONE_STEP_MS) setPast((steps) => [...steps.slice(-99), before]);
    last.current = { tag, at: time };
    now.current = next;
    setFuture([]);
    setLook(next);
    save({ look: next });
  }, [save]);

  const step = useCallback((from: Look[], take: (rest: Look[]) => void, keep: (add: (steps: Look[]) => Look[]) => void) => {
    const to = from.at(-1);
    if (!to) return;
    const before = now.current;
    take(from.slice(0, -1));
    keep((steps) => [...steps, before]);
    last.current = { tag: "", at: 0 };
    setLook(to);
    save({ look: to });
  }, [save]);
  const undo = () => step(past, setPast, setFuture);
  const redo = () => step(future, setFuture, setPast);

  const removeObject = (id: string) => {
    edit((old) => ({ ...old, objects: old.objects.filter((object) => object.id !== id) }));
    setPicked(null);
  };

  const keys = useRef<(event: KeyboardEvent) => void>(() => {});
  keys.current = (event) => {
    const typing = event.target instanceof HTMLElement && event.target.closest("input:not([type=range]):not([type=color]), textarea, [contenteditable]");
    if (typing || exporting) return;
    if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === "z") {
      event.preventDefault();
      if (event.shiftKey) redo();
      else undo();
    } else if ((event.key === "Backspace" || event.key === "Delete") && picked) {
      event.preventDefault();
      removeObject(picked);
    } else if (event.key === "Escape") setPicked(null);
  };
  useEffect(() => {
    const press = (event: KeyboardEvent) => keys.current(event);
    window.addEventListener("keydown", press);
    return () => window.removeEventListener("keydown", press);
  }, []);

  const dice = async () => {
    try {
      const { look: thrown } = await api.random();
      setPicked(null);
      edit((old) => ({ ...thrown, view: old.view, background: old.background.style === "none" ? old.background : thrown.background }));
    } catch (error) {
      toast({ title: "The dice did not roll", message: messageOf(error), severity: "error" });
    }
  };

  const shown = { look, edit, picked, onPick: setPicked };
  return (
    <div className="avm-editor">
      <header className="avm-toolbar" style={{ height: "var(--toolbar-height)" }}>
        <Input
          className="avm-toolbar__name" aria-label="Name" value={name}
          onChange={(event) => { setName(event.target.value); if (event.target.value.trim()) save({ name: event.target.value.trim() }); }}
          onBlur={() => { if (!name.trim()) setName(avatar.name); }}
        />
        <span className="avm-toolbar__space" />
        <Button variant="ghost" size="icon" aria-label="Undo" title="Undo" disabled={!past.length} onClick={undo}><Undo2 /></Button>
        <Button variant="ghost" size="icon" aria-label="Redo" title="Redo" disabled={!future.length} onClick={redo}><Redo2 /></Button>
        <Button variant="outline" onClick={() => void dice()}><Dices /> Random</Button>
        <Button onClick={() => setExporting(true)}><Download /> Export…</Button>
      </header>
      <div className="avm-editor__body">
        <Stage
          {...shown}
          onMenu={(x, y, object) => onMenu({
            x, y,
            // What stands on the screen, also when its last change is still being saved.
            items: menuFor({ ...avatar, name: name.trim() || avatar.name, look }, [
              { label: "Export…", icon: Download, onAction: () => setExporting(true) },
              ...(object ? [{ label: `Remove ${KIT.objects[look.objects.find((o) => o.id === object)?.part ?? ""]?.label.toLowerCase() ?? "object"}`, icon: Trash2, onAction: () => removeObject(object) }] : []),
            ]),
          })}
        />
        <aside className="avm-panel" style={{ width: panelSize.size }} aria-label="What the avatar is made of">
          <ResizeHandle edge="left" {...panelSize.handleProps} />
          <div className="avm-panel__tabs"><SegmentedToggle full value={panel} onChange={setPanel} options={PANELS} aria-label="Part" /></div>
          <div className="avm-panel__scroll">
            {panel === "body" && <BodyPanel {...shown} />}
            {panel === "face" && <FacePanel {...shown} />}
            {panel === "objects" && <ObjectsPanel {...shown} onRemove={removeObject} />}
            {panel === "background" && <BackgroundPanel {...shown} />}
          </div>
        </aside>
      </div>
      {exporting && <ExportModal api={api} avatarId={avatar.id} look={look} beforeExport={flush} onClose={() => setExporting(false)} />}
    </div>
  );
}
