import { type KeyboardEvent, type PointerEvent, useEffect, useRef } from 'react';
import type { Camera, Pair } from '../../lib/types.ts';
import styles from './MarkStreet.module.css';
import { type Marks, middleOf } from './place.ts';

const CORNERS = ['foot, left', 'foot, right', 'top, left', 'top, right'];
const ENDS = [
  { end: 'bowler', name: "Bowler's end" },
  { end: 'batter', name: "Batter's end" },
] as const;
export type End = keyof Marks;

interface Props {
  still: ImageBitmap;
  marks: Marks;
  camera: Camera | null;
  /** One wicket, large, with a grip at each corner. Without it, both are moved as a whole. */
  close?: End;
  onChange: (marks: Marks) => void;
}

/** The part of the picture that is shown. Its shape is always that of the picture. */
interface Window {
  left: number;
  top: number;
  size: number;
}

/** Large enough for the wicket and its grips, also if it was only roughly in its place. */
function windowAt(marks: Pair[]): Window {
  const [x, y] = middleOf(marks);
  const across = Math.max(...marks.map((mark) => Math.abs(mark[0] - x)));
  const down = Math.max(...marks.map((mark) => Math.abs(mark[1] - y)));
  const size = Math.min(1, Math.max(0.14, 4.4 * Math.max(across, down)));
  const inside = (middle: number) => Math.max(0, Math.min(1 - size, middle - size / 2));
  return { left: inside(x), top: inside(y), size };
}

/** The wickets are pulled to where they are in the picture. */
export function MarkStreet({ still, marks, camera, close, onChange }: Props) {
  const frame = useRef<HTMLDivElement>(null);
  const picture = useRef<HTMLCanvasElement>(null);
  const grabbed = useRef<Pair>([0, 0]);
  // While a corner is pulled, the picture must not move below the finger.
  const kept = useRef<{ close?: End; window: Window }>(undefined);
  if (!kept.current || kept.current.close !== close) {
    const window = close ? windowAt(marks[close]) : { left: 0, top: 0, size: 1 };
    kept.current = { close, window };
  }
  const { left, top, size } = kept.current.window;
  const { width, height } = still;

  useEffect(() => {
    const pencil = picture.current?.getContext('2d');
    if (!pencil) return;
    pencil.imageSmoothingQuality = 'high';
    const part = [left * width, top * height, size * width, size * height] as const;
    pencil.drawImage(still, ...part, 0, 0, width, height);
  }, [still, left, top, size, width, height]);

  const grips = close
    ? marks[close].map((at, i) => ({ end: close, corner: i, at }))
    : ENDS.map(({ end }) => ({ end, corner: undefined, at: middleOf(marks[end]) }));

  const move = (end: End, corner: number | undefined, [dx, dy]: Pair) => {
    const moved = marks[end].map(([x, y], i): Pair => {
      if (corner !== undefined && corner !== i) return [x, y];
      return [Math.max(0, Math.min(1, x + dx)), Math.max(0, Math.min(1, y + dy))];
    });
    onChange({ ...marks, [end]: moved });
  };
  const place = (event: PointerEvent): Pair => {
    const box = frame.current?.getBoundingClientRect();
    if (!box) return [0, 0];
    return [
      left + (size * (event.clientX - box.left)) / box.width,
      top + (size * (event.clientY - box.top)) / box.height,
    ];
  };
  const press = (event: KeyboardEvent, end: End, corner?: number) => {
    const by = event.shiftKey ? 10 : 1;
    const steps: Record<string, Pair> = {
      ArrowLeft: [-by, 0],
      ArrowRight: [by, 0],
      ArrowUp: [0, -by],
      ArrowDown: [0, by],
    };
    const step = steps[event.key];
    if (!step) return;
    event.preventDefault();
    move(end, corner, [step[0] / width, step[1] / height]);
  };

  return (
    <div className={styles.street} ref={frame}>
      <canvas ref={picture} width={width} height={height}>
        A picture of the street from behind the bowler.
      </canvas>
      <svg
        viewBox={`${left * width} ${top * height} ${size * width} ${size * height}`}
        aria-hidden="true"
      >
        {camera && <Pitch camera={camera} />}
        {ENDS.map(({ end }) => (
          <polygon
            key={end}
            points={[0, 1, 3, 2]
              .map((i): Pair => marks[end][i] ?? [0, 0])
              .map(([x, y]) => `${x * width},${y * height}`)
              .join(' ')}
          />
        ))}
      </svg>
      {grips.map(({ end, corner, at }) => {
        const name = ENDS.find((one) => one.end === end)?.name;
        const what = corner === undefined ? name : `${name}, ${CORNERS[corner]}`;
        return (
          <button
            key={`${end}${corner}`}
            type="button"
            aria-label={`${what}. Move it with the arrow keys.`}
            className={styles.grip}
            data-corner={corner}
            style={{
              left: `${(100 * (at[0] - left)) / size}%`,
              top: `${(100 * (at[1] - top)) / size}%`,
            }}
            onPointerDown={(event) => {
              event.currentTarget.setPointerCapture(event.pointerId);
              const [x, y] = place(event);
              grabbed.current = [at[0] - x, at[1] - y];
            }}
            onPointerMove={(event) => {
              if (!event.currentTarget.hasPointerCapture(event.pointerId)) return;
              const [x, y] = place(event);
              const [dx, dy] = grabbed.current;
              move(end, corner, [x + dx - at[0], y + dy - at[1]]);
            }}
            onKeyDown={(event) => press(event, end, corner)}
          />
        );
      })}
    </div>
  );
}

/** Where the engine thinks the pitch is. If it lies on the street, everything is right. */
function Pitch({ camera }: { camera: Camera }) {
  const [a, b] = [camera.bowler, camera.batter];
  const line = (from?: Pair, to?: Pair) =>
    from && to && <line x1={from[0]} y1={from[1]} x2={to[0]} y2={to[1]} />;
  return (
    <g className={styles.pitch}>
      {line(a[0], b[0])}
      {line(a[1], b[1])}
    </g>
  );
}
