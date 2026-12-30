import type { Looked } from '../../lib/engine.worker.ts';
import type { Frame, Moment } from '../../lib/types.ts';

/** So many seconds before an appeal are kept. */
const KEEP = 6;
/** Pictures need much memory, spots need none. So of quick cameras not every picture is kept. */
const GAP = 1 / 34;

/** The last seconds of the street. */
export class Ring {
  #frames: Frame[] = [];
  #moments: Moment[] = [];

  add({ time, spots, picture }: Looked) {
    this.#moments.push({ time, spots });
    const last = this.#frames.at(-1);
    if (last && time - last.time < GAP * 0.9) picture.close();
    else this.#frames.push({ time, picture });
    this.#drop(time - KEEP);
  }

  /** Which part of the pictures a slow phone left out, 0 to 1. */
  missing(): number {
    const times = this.#moments.map(({ time }) => time).sort((a, b) => a - b);
    const gaps = times.slice(1).map((time, i) => time - (times[i] as number));
    // Most films have pictures at even distances, so a short gap is the true one.
    const usual = [...gaps].sort((a, b) => a - b)[Math.floor(gaps.length * 0.1)];
    if (!usual) return 1;
    const lost = gaps.reduce((sum, gap) => sum + Math.max(0, Math.round(gap / usual) - 1), 0);
    return lost / (lost + times.length);
  }

  /** Everything that is there. It belongs to the one who asks, and the ring begins again. */
  take(): { frames: Frame[]; moments: Moment[] } {
    const all = { frames: this.#frames, moments: this.#moments };
    this.#frames = [];
    this.#moments = [];
    return all;
  }

  clear() {
    forget(this.take().frames);
  }

  #drop(before: number) {
    const old = this.#frames.findIndex((frame) => frame.time >= before);
    forget(this.#frames.splice(0, Math.max(0, old)));
    const first = this.#moments.findIndex((moment) => moment.time >= before);
    this.#moments.splice(0, Math.max(0, first));
  }
}

export function forget(frames: Frame[]) {
  for (const { picture } of frames) picture.close();
}
