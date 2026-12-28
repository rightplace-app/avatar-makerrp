import type { AppletCtx } from "@rightplace/applet-sdk/v2";
import type { Avatar } from "./look.js";

const DAYS_30 = 2_592_000;

export type Toast = (data: { title: string; message?: string; severity?: "error" | "warning" | "success" | "info" }) => void;

/** Put a line on the clipboard that an agent can read the avatar by (an rpid). */
export async function copyContext(ctx: AppletCtx, avatar: Pick<Avatar, "id" | "name">, toast: Toast): Promise<void> {
  let line = `“${avatar.name}” (avatar ${avatar.id})`;
  let without = "";
  try {
    const ids = ctx.sdk.contextIds;
    if (!ids) throw new Error("This RightPlace has no context ids yet.");
    const { rpid } = await ids.create({
      kind: "avatar-maker.avatar",
      title: avatar.name,
      refs: [{ type: "avatar", id: avatar.id, resourceId: ctx.resourceId, label: avatar.name }],
      text: "",
      ttlSeconds: DAYS_30,
      reuse: true,
    });
    line = `“${avatar.name}” (${rpid}, read it with \`rprp context ${rpid}\`)`;
  } catch (error) {
    without = error instanceof Error ? error.message : String((error as { message?: unknown } | null)?.message ?? error);
  }
  try {
    await ctx.sdk.clipboard!.write(line);
    toast(without ? { title: "Copied without an rpid", message: without, severity: "warning" } : { title: "Context copied", message: "Paste it into your agent's chat.", severity: "success" });
  } catch (error) {
    toast({ title: "Nothing was copied", message: error instanceof Error ? error.message : String(error), severity: "error" });
  }
}
