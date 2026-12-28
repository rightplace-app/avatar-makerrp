import type { AppletCtx } from "@rightplace/applet-sdk/v2";
import { withFolder } from "./lib/folder.js";
import type { Avatar, AvatarRow, Look } from "./lib/look.js";

export interface Shot { avatarId: string; size: number; format: "png" | "jpeg"; transparent: boolean }

/** The Applet's own methods for the folder this page shows: the ones an agent calls. */
export function api(ctx: AppletCtx) {
  const call = <T>(verb: string, params: Record<string, unknown> = {}): Promise<T> => {
    const method = (ctx.methods as unknown as Record<string, ((p: unknown) => Promise<unknown>) | undefined>)[`@rightplace/avatar-maker.${verb}`];
    if (!method) return Promise.reject(new Error(`${verb} is not available`));
    return withFolder(() => method({ resourceId: ctx.resourceId, ...params }) as Promise<T>);
  };
  return {
    list: () => call<AvatarRow[]>("listAvatars", { withLook: true }),
    get: (avatarId: string) => call<Avatar>("getAvatar", { avatarId }),
    create: (given: { name?: string; look?: Look; from?: string } = {}) => call<Avatar>("createAvatar", given),
    update: (avatarId: string, change: { name?: string; look?: Look }) => call<Avatar>("updateAvatar", { avatarId, ...change }),
    remove: (avatarId: string) => call("deleteAvatar", { avatarId }),
    random: () => call<{ seed: string; look: Look }>("randomLook"),
    saveImageAs: (shot: Shot) => call<{ path: string } | null>("saveImageAs", { ...shot }),
  };
}

export type Api = ReturnType<typeof api>;

export const messageOf = (error: unknown): string =>
  error instanceof Error ? error.message : typeof error === "string" ? error : String((error as { message?: unknown } | null)?.message ?? error);
