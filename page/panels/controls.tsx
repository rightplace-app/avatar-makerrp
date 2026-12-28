import { useEffect, useState, type ReactNode } from "react";
import type { Look } from "../lib/look.js";
import { thumbnail } from "../three/view.js";

export function Group({ label, children }: { label: string; children: ReactNode }) {
  return (
    <section className="avm-group">
      <h3 className="avm-group__label">{label}</h3>
      {children}
    </section>
  );
}

export interface Tile { id: string; label: string; look: Look }

/** Things to choose from, each shown on the avatar as it is now. */
export function Tiles({ label, tiles, value, onChoose }: { label: string; tiles: Tile[]; value?: string; onChoose: (id: string) => void }) {
  return (
    <div className="avm-tiles" role="group" aria-label={label}>
      {tiles.map((tile) => (
        <button key={tile.id} type="button" className={`avm-tile${tile.id === value ? " avm-tile--active" : ""}`} aria-pressed={value === undefined ? undefined : tile.id === value} title={tile.label} aria-label={tile.label} onClick={() => onChoose(tile.id)}>
          <Little look={tile.look} />
        </button>
      ))}
    </div>
  );
}

const queue: (() => void)[] = [];
let running = false;
/** Little pictures are drawn one per frame, so that the page stays quick. */
function later(job: () => void): () => void {
  queue.push(job);
  if (!running) {
    running = true;
    const next = () => {
      queue.shift()?.();
      if (queue.length) requestAnimationFrame(next);
      else running = false;
    };
    requestAnimationFrame(next);
  }
  return () => {
    const i = queue.indexOf(job);
    if (i >= 0) queue.splice(i, 1);
  };
}

function Little({ look }: { look: Look }) {
  const key = JSON.stringify(look);
  const [url, setUrl] = useState("");
  useEffect(() => {
    let drop = () => {};
    // Wait for a colour that is still being dragged.
    const timer = setTimeout(() => { drop = later(() => { try { setUrl(thumbnail(look)); } catch { /* no 3D here: the tile keeps its name */ } }); }, url ? 250 : 0);
    return () => { clearTimeout(timer); drop(); };
  }, [key]);
  return url ? <img src={url} alt="" draggable={false} /> : <span className="avm-tile__wait" />;
}

const SWATCHES = ["#8fd3ff", "#6c7bff", "#c9b6ff", "#e0aaff", "#ff8fab", "#ef476f", "#ff9e80", "#f4a261", "#ffd166", "#b8e986", "#59c9a5", "#7ce0c3", "#ffffff", "#f7f3ee", "#8a7f9b", "#2d3047"];

export function ColorField({ label, value, onChange, extra }: { label: string; value: string; onChange: (color: string) => void; extra?: { value: string; label: string; color: string } }) {
  const shown = extra && value === extra.value ? extra.color : value;
  return (
    <div className="avm-field">
      <span className="avm-field__label">{label}</span>
      <div className="avm-swatches">
        <label className="avm-swatch avm-swatch--own" style={{ background: shown }} title="Any colour">
          <input type="color" aria-label={`${label}: any colour`} value={shown} autoComplete="off" autoCorrect="off" autoCapitalize="off" spellCheck={false} onChange={(event) => onChange(event.target.value)} />
        </label>
        {extra && <button type="button" className={`avm-swatch avm-swatch--body${value === extra.value ? " avm-swatch--active" : ""}`} style={{ background: extra.color }} title={extra.label} aria-label={extra.label} onClick={() => onChange(extra.value)} />}
        {SWATCHES.map((color) => (
          <button key={color} type="button" className={`avm-swatch${color === value ? " avm-swatch--active" : ""}`} style={{ background: color }} aria-label={color} aria-pressed={color === value} onClick={() => onChange(color)} />
        ))}
      </div>
    </div>
  );
}

export function Slider({ label, value, min, max, step = 0.01, onChange }: { label: string; value: number; min: number; max: number; step?: number; onChange: (value: number) => void }) {
  return (
    <label className="avm-field avm-field--row">
      <span className="avm-field__label">{label}</span>
      <input type="range" autoComplete="off" autoCorrect="off" autoCapitalize="off" spellCheck={false} min={min} max={max} step={step} value={value} onChange={(event) => onChange(Number(event.target.value))} />
    </label>
  );
}
