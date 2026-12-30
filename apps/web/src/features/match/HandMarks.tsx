import { type KeyboardEvent, type PointerEvent, useEffect, useRef, useState } from 'react';
import type { Frame, Spot } from '../../lib/types.ts';
import type { View } from '../../lib/view.ts';
import styles from './HandMarks.module.css';

const [WIDE, HIGH] = [960, 720];
/** Fewer do not say enough about how it flies. */
const LEAST = 5;

interface Props {
  frames: Frame[];
  view: View;
  onDone: (marks: Spot[], met: number | null) => void;
}

/** Somebody shows the ball, picture by picture, if the phone did not find it. */
export function HandMarks({ frames, view, onDone }: Props) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const [at, setAt] = useState(() => Math.floor(frames.length / 3));
  const [marks, setMarks] = useState<ReadonlyMap<number, Spot>>(new Map());
  const [met, setMet] = useState<number | null>(null);
  const [cross, setCross] = useState<[number, number]>([WIDE / 2, HIGH / 2]);
  const frame = frames[at];
  const scale = WIDE / view.width;

  useEffect(() => {
    const pencil = canvas.current?.getContext('2d');
    if (!pencil || !frame) return;
    pencil.drawImage(frame.picture, 0, 0, WIDE, HIGH);
    const ring = (x: number, y: number, radius: number, colour: string) => {
      pencil.beginPath();
      pencil.arc(x, y, radius, 0, 2 * Math.PI);
      pencil.lineWidth = 3;
      pencil.strokeStyle = colour;
      pencil.stroke();
    };
    for (const [time, { u, v }] of marks) {
      const now = time === frame.time;
      ring((u - view.left) * scale, (v - view.top) * scale, now ? 14 : 6, now ? '#ffe34d' : '#fff');
    }
    const [x, y] = cross;
    pencil.beginPath();
    for (const [dx, dy] of [
      [1, 0],
      [-1, 0],
      [0, 1],
      [0, -1],
    ] as const) {
      pencil.moveTo(x + 8 * dx, y + 8 * dy);
      pencil.lineTo(x + 26 * dx, y + 26 * dy);
    }
    pencil.lineWidth = 2;
    pencil.strokeStyle = '#ffe34d';
    pencil.stroke();
  }, [frame, marks, cross, view, scale]);

  if (!frame) return null;

  const mark = ([x, y]: [number, number]) => {
    const spot = { u: view.left + x / scale, v: view.top + y / scale, radius: 0, alike: 1 };
    setCross([x, y]);
    setMarks(new Map([...marks, [frame.time, { ...spot, time: frame.time }]]));
    // The next picture, while the finger is still near.
    setTimeout(() => setAt((now) => Math.min(frames.length - 1, now + 1)), 220);
  };
  const press = (event: PointerEvent<HTMLCanvasElement>) => {
    const box = event.currentTarget.getBoundingClientRect();
    mark([
      ((event.clientX - box.left) / box.width) * WIDE,
      ((event.clientY - box.top) / box.height) * HIGH,
    ]);
  };
  const key = (event: KeyboardEvent) => {
    const by = event.shiftKey ? 20 : 3;
    const steps: Record<string, [number, number]> = {
      ArrowLeft: [-by, 0],
      ArrowRight: [by, 0],
      ArrowUp: [0, -by],
      ArrowDown: [0, by],
    };
    const step = steps[event.key];
    if (step) setCross(([x, y]) => [x + step[0], y + step[1]]);
    else if (event.key === 'Enter') mark(cross);
    else return;
    event.preventDefault();
  };

  const all = [...marks.values()].sort((a, b) => a.time - b.time);
  return (
    <section className={styles.marks} aria-label="Mark the ball by hand">
      <h2>Show me the ball</h2>
      <p>
        Tap the middle of the ball in at least {LEAST} pictures, from the hand to the batter. The
        pictures after it pitched count most.
      </p>
      <canvas
        ref={canvas}
        width={WIDE}
        height={HIGH}
        tabIndex={0}
        onPointerDown={press}
        onKeyDown={key}
      >
        One picture of the film.
      </canvas>
      <div className={styles.steps}>
        <button type="button" className="button" onClick={() => setAt(Math.max(0, at - 1))}>
          Back
        </button>
        <input
          type="range"
          aria-label="Picture"
          min={0}
          max={frames.length - 1}
          value={at}
          onChange={(event) => setAt(Number(event.target.value))}
        />
        <button
          type="button"
          className="button"
          onClick={() => setAt(Math.min(frames.length - 1, at + 1))}
        >
          Next
        </button>
      </div>
      <label className={styles.met}>
        <input
          type="checkbox"
          checked={met === frame.time}
          onChange={(event) => setMet(event.target.checked ? frame.time : null)}
        />
        In this picture it meets the batter
      </label>
      <button
        type="button"
        className="button strong"
        disabled={all.length < LEAST}
        onClick={() => onDone(all, met)}
      >
        {all.length < LEAST ? `${LEAST - all.length} more to go` : `Judge with ${all.length} marks`}
      </button>
    </section>
  );
}
