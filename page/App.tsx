import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { Button, useConfirm, useToast } from "@rightplace/ui";
import { useAppletQuery, useAppletUiState, useSidebarHost, type AppletCtx, type SidebarAction } from "@rightplace/applet-sdk/v2";
import { Dices, Plus } from "lucide-react";
import { api, messageOf } from "./api.js";
import { Editor } from "./Editor.js";
import { buildAvatarsSidebarModel } from "./lib/avatars-host-sidebar.js";
import type { AvatarRow } from "./lib/look.js";
import { thumbnail } from "./three/view.js";

/** A sidebar row takes a picture of at most 32,768 characters. */
const ICON_LIMIT = 32_768;

function face(avatar: AvatarRow): string | undefined {
  try {
    const url = thumbnail({ ...avatar.look, view: { ...avatar.look.view, zoom: 1.05 }, background: { ...avatar.look.background, style: "none" } }, 48);
    return url.length <= ICON_LIMIT ? url : undefined;
  } catch {
    return undefined;
  }
}

export default function App({ ctx }: { ctx: AppletCtx }) {
  const methods = useMemo(() => api(ctx), [ctx]);
  const toast = useToast();
  const confirm = useConfirm();
  const [openId, setOpenId] = useAppletUiState<string | null>(ctx, `avatar-maker:${ctx.resourceId}:open`, null);
  const [busy, setBusy] = useState(false);
  const listed = useAppletQuery(ctx, useCallback(() => methods.list(), [methods]));
  const avatars = listed.data ?? null;
  const open = avatars?.find((avatar) => avatar.id === openId) ?? avatars?.[0] ?? null;

  const model = useMemo(() => buildAvatarsSidebarModel({ avatars, openId: open?.id ?? null, picture: face }), [avatars, open?.id]);

  const failed = (title: string) => (error: unknown) => toast({ title, message: messageOf(error), severity: "error" });
  const create = async (from?: AvatarRow) => {
    if (busy) return;
    setBusy(true);
    try {
      const made = await methods.create(from ? { name: `${from.name} copy`, look: from.look } : {});
      setOpenId(made.id);
    } catch (error) {
      failed("The avatar was not made")(error);
    } finally {
      setBusy(false);
    }
  };
  const remove = async (avatar: AvatarRow) => {
    if (await confirm({ title: `Delete ${avatar.name}?`, description: "It goes to the Trash. Pictures you saved stay.", confirmLabel: "Delete", variant: "danger" }))
      await methods.remove(avatar.id).catch(failed("The avatar was not deleted"));
  };

  const { hostSidebar } = useSidebarHost({
    ctx,
    model,
    onAction: (action: SidebarAction, host) => {
      if (action.type === "select") setOpenId(action.id);
      if (action.type === "toolbar" && action.id === "newAvatar") void create();
      if (action.type === "contextMenu") {
        const avatar = avatars?.find((row) => row.id === action.id);
        if (avatar) host.presentMenu(action.token, [{ label: "Duplicate", onAction: () => void create(avatar) }, { label: "Delete", danger: true, onAction: () => void remove(avatar) }]);
      }
    },
  });
  const ownList = useSettled(hostSidebar, ctx);

  return (
    <div className="avm-page">
      {ownList && (
        <nav className="avm-list" aria-label="Avatars">
          <Button variant="outline" onClick={() => void create()}><Plus /> New avatar</Button>
          {avatars?.map((avatar) => (
            <button
              key={avatar.id} type="button" className={`avm-list__row${avatar.id === open?.id ? " avm-list__row--active" : ""}`} aria-current={avatar.id === open?.id}
              data-rp-id={avatar.id} data-rp-type="avatar-maker.avatar" data-rp-label={avatar.name} data-rp-source={ctx.resourceId}
              onClick={() => setOpenId(avatar.id)}
            >
              <img src={face(avatar)} alt="" /> <span>{avatar.name}</span>
            </button>
          ))}
        </nav>
      )}
      {open ? (
        <Editor key={open.id} ctx={ctx} api={methods} avatar={open} />
      ) : (
        <div className="avm-empty">
          {listed.error ? <p>{messageOf(listed.error)}</p> : avatars === null ? <div className="avm-skeleton" aria-label="Loading" /> : (
            <>
              <p>Every avatar starts with a throw of the dice.</p>
              <Button size="lg" disabled={busy} onClick={() => void create()}><Dices /> Make an avatar</Button>
            </>
          )}
        </div>
      )}
    </div>
  );
}

/** True once it is clear that RightPlace does not show the list: at once where it cannot, else after a second. */
function useSettled(hostSidebar: boolean, ctx: AppletCtx): boolean {
  const never = !ctx.sdk.workspaces?.setSidebar;
  const [waited, setWaited] = useState(never);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  useEffect(() => {
    timer.current = setTimeout(() => setWaited(true), 1200);
    return () => { if (timer.current) clearTimeout(timer.current); };
  }, []);
  return waited && !hostSidebar;
}
