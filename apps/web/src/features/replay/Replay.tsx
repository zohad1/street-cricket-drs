import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import type { Frame, Report } from '../../lib/types.ts';
import type { View } from '../../lib/view.ts';
import styles from './Replay.module.css';

/** The film runs so much slower than it was. */
const SLOW = 0.3;
/** So long the end stays, in seconds. */
const REST = 1.4;

const still = () => matchMedia('(prefers-reduced-motion: reduce)').matches;

interface Props {
  frames: Frame[];
  view: View;
  report?: Report;
  /** Shows what the phone saw in each picture. */
  dots?: boolean;
}

/** The film again, with the way of the ball drawn into it, and on to the wicket. */
export function Replay({ frames, view, report, dots = false }: Props) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const [playing, setPlaying] = useState(() => !still());
  const { from, to } = useMemo(() => {
    const [first, last] = [frames[0]?.time ?? 0, frames.at(-1)?.time ?? 1];
    if (!report) return { from: first, to: last };
    const seen = report.path[0]?.time ?? first;
    return { from: Math.max(first, seen - 0.2), to: report.end.time };
  }, [frames, report]);
  const now = useRef(to);
  const [shown, setShown] = useState(to);

  const draw = useCallback(
    (time: number) => {
      const pencil = canvas.current?.getContext('2d');
      if (!pencil) return;
      // After the batter, only the ball goes on.
      const until = report ? Math.min(time, report.impact.time) : time;
      const frame = frames.findLast((one) => one.time <= until + 1e-6) ?? frames[0];
      const { width, height } = pencil.canvas;
      if (frame) pencil.drawImage(frame.picture, 0, 0, width, height);
      if (report) drawWay(pencil, report, view, time, dots);
    },
    [frames, report, view, dots],
  );

  useEffect(() => {
    now.current = playing ? from : to;
    setShown(now.current);
    draw(now.current);
    if (!playing) return;
    let last = performance.now();
    let turn = 0;
    const step = (moment: number) => {
      now.current += ((moment - last) / 1000) * SLOW;
      last = moment;
      if (now.current > to + REST * SLOW) now.current = from;
      const time = Math.min(now.current, to);
      setShown(time);
      draw(time);
      turn = requestAnimationFrame(step);
    };
    turn = requestAnimationFrame(step);
    return () => cancelAnimationFrame(turn);
  }, [playing, from, to, draw]);

  const seek = (time: number) => {
    setPlaying(false);
    // The effect above draws the end once. This comes after it.
    requestAnimationFrame(() => {
      now.current = time;
      setShown(time);
      draw(time);
    });
  };

  return (
    <div className={styles.replay}>
      <canvas ref={canvas} width={960} height={720} className={styles.picture}>
        The film of this ball.
      </canvas>
      <div className={styles.controls}>
        <button type="button" onClick={() => setPlaying(!playing)}>
          {playing ? 'Stop' : 'Play'}
        </button>
        <input
          type="range"
          aria-label="Time in the film"
          min={from}
          max={to}
          step={0.001}
          value={shown}
          onChange={(event) => seek(Number(event.target.value))}
        />
      </div>
    </div>
  );
}

function drawWay(
  pencil: CanvasRenderingContext2D,
  report: Report,
  view: View,
  time: number,
  dots: boolean,
) {
  const scale = pencil.canvas.width / view.width;
  const at = ({ u, v }: { u: number; v: number }) =>
    [(u - view.left) * scale, (v - view.top) * scale] as const;
  const style = getComputedStyle(pencil.canvas);
  const colour = (name: string) => style.getPropertyValue(name);
  const line = (from: number, to: number, name: string, dashes: number[]) => {
    const points = report.path.filter((point) => point.time >= from && point.time <= to);
    if (points.length < 2) return;
    pencil.beginPath();
    for (const point of points) pencil.lineTo(...at(point));
    pencil.setLineDash(dashes);
    pencil.lineCap = 'round';
    pencil.lineJoin = 'round';
    pencil.strokeStyle = colour('--tar');
    pencil.lineWidth = 11;
    pencil.globalAlpha = 0.35;
    pencil.stroke();
    pencil.globalAlpha = 1;
    pencil.strokeStyle = colour(name);
    pencil.lineWidth = 6;
    pencil.stroke();
    pencil.setLineDash([]);
  };
  const { impact, bounce } = report;
  line(0, Math.min(time, impact.time), '--ball', []);
  if (time > impact.time) line(impact.time, time, '--out-bright', [2, 13]);
  const ring = (point: { u: number; v: number }, radius: number, name: string) => {
    pencil.beginPath();
    pencil.arc(...at(point), radius, 0, 2 * Math.PI);
    pencil.lineWidth = 3;
    pencil.strokeStyle = colour(name);
    pencil.stroke();
  };
  if (dots) for (const spot of report.spots) if (spot.time <= time) ring(spot, 4, '--chalk');
  if (bounce && bounce.time <= time) {
    const [x, y] = at(bounce);
    pencil.beginPath();
    pencil.ellipse(x, y, 20, 8, 0, 0, 2 * Math.PI);
    pencil.lineWidth = 4;
    pencil.strokeStyle = colour('--chalk');
    pencil.stroke();
  }
  const ball = report.path.findLast((point) => point.time <= time);
  if (ball) {
    pencil.beginPath();
    pencil.arc(...at(ball), 9, 0, 2 * Math.PI);
    pencil.fillStyle = colour(time > impact.time ? '--out-bright' : '--ball');
    pencil.fill();
    pencil.lineWidth = 2;
    pencil.strokeStyle = colour('--tar');
    pencil.stroke();
  }
}
