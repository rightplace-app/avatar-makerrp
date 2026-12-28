// The avatars in RightPlace's left sidebar (`ctx.sdk.workspaces.setSidebar`). Pure builder: the page
// owns the state, RightPlace draws the rows.

import type { SidebarModel } from "@rightplace/applet-sdk/v2";
import type { AvatarRow } from "./look.js";

export interface SidebarInput { avatars: AvatarRow[] | null; failed: boolean; openId: string | null; picture: (avatar: AvatarRow) => string | undefined }

export function buildAvatarsSidebarModel({ avatars, failed, openId, picture }: SidebarInput): SidebarModel {
  return {
    toolbar: { items: [{ type: "button", id: "newAvatar", icon: "Plus", label: "New avatar" }] },
    body: [
      {
        type: "section",
        id: "avatars",
        label: "Avatars",
        loading: avatars === null && !failed,
        emptyText: avatars === null ? "Not read yet." : "No avatars yet.",
        content: {
          type: "list",
          id: "avatar-list",
          multiSelect: false,
          selected: openId ? [openId] : [],
          items: (avatars ?? []).map((avatar) => {
            const iconImage = picture(avatar);
            return { id: avatar.id, label: avatar.name, icon: "Smile", ...(iconImage ? { iconImage } : {}), ...(avatar.agent ? { badges: [{ icon: "Bot", title: "An agent's face" }] } : {}) };
          }),
        },
      },
    ],
  };
}
