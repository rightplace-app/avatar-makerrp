// RightPlace gives an Applet its folder for one call at a time, and gives it anew after an update,
// a new build or a move. In between a call can be refused: the methods then answer
// `folder_not_open` before they read or write anything, so the same call can simply be made again.

const NOT_OPEN = "folder_not_open";
const WAITS_MS = [400, 1500, 4000];

export const folderNotOpen = (error: unknown): boolean => (error as { code?: unknown } | null)?.code === NOT_OPEN;

/** Make the call, and again while RightPlace opens the folder. The last refusal is the answer. */
export async function withFolder<T>(call: () => Promise<T>): Promise<T> {
  for (const wait of WAITS_MS) {
    try {
      return await call();
    } catch (error) {
      if (!folderNotOpen(error)) throw error;
      await new Promise((resolve) => setTimeout(resolve, wait));
    }
  }
  return call();
}
