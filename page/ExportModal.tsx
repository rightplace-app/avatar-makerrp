import { useState } from "react";
import { Button, Checkbox, Modal, SegmentedToggle, useToast } from "@rightplace/ui";
import { messageOf, type Api } from "./api.js";
import type { Look } from "./lib/look.js";
import { thumbnail } from "./three/view.js";

const SIZES = ["256", "512", "1024", "2048"] as const;

export function ExportModal({ api, avatarId, look, beforeExport, onClose }: { api: Api; avatarId: string; look: Look; beforeExport: () => Promise<void>; onClose: () => void }) {
  const toast = useToast();
  const [size, setSize] = useState<(typeof SIZES)[number]>("1024");
  const [format, setFormat] = useState<"png" | "jpeg">("png");
  const [clear, setClear] = useState(look.background.style === "none");
  const [busy, setBusy] = useState(false);
  const transparent = format === "png" && clear;

  const save = async () => {
    if (busy) return;
    setBusy(true);
    try {
      await beforeExport();
      const saved = await api.saveImageAs({ avatarId, size: Number(size), format, transparent });
      if (saved) {
        toast({ title: "Picture saved", message: saved.path });
        onClose();
      }
    } catch (error) {
      toast({ title: "The picture was not saved", message: messageOf(error), severity: "error" });
    } finally {
      setBusy(false);
    }
  };
  return (
    <Modal open onClose={onClose} size="sm" aria-label="Export the avatar">
      <Modal.Header>Export</Modal.Header>
      <Modal.Body>
        <div className="avm-export">
          <img
            className={`avm-export__picture${transparent ? " avm-stage__canvas--clear" : ""}`} alt="The avatar from the angle it has now"
            src={thumbnail(clear ? { ...look, background: { ...look.background, style: "none" } } : look, 400)}
          />
          <SegmentedToggle full aria-label="Size in pixels" value={size} onChange={setSize} options={SIZES.map((value) => ({ value, label: value }))} />
          <SegmentedToggle full aria-label="File type" value={format} onChange={setFormat} options={[{ value: "png", label: "PNG" }, { value: "jpeg", label: "JPEG" }]} />
          <label className="avm-check"><Checkbox disabled={format === "jpeg"} checked={transparent} onCheckedChange={(on) => setClear(on === true)} /> Transparent background</label>
        </div>
      </Modal.Body>
      <Modal.Footer>
        <Button variant="outline" size="lg" className="flex-1" onClick={onClose}>Cancel</Button>
        <Button size="lg" className="flex-1" disabled={busy} onClick={() => void save()}>{busy ? "Drawing…" : "Save picture…"}</Button>
      </Modal.Footer>
    </Modal>
  );
}
