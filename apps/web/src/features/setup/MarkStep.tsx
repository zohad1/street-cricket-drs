import { useEffect, useState } from 'react';
import type { Camera } from '../../lib/types.ts';
import styles from './MarkStep.module.css';
import { type End, MarkStreet } from './MarkStreet.tsx';
import type { Marks, Place } from './place.ts';
import { StreetForm } from './StreetForm.tsx';

/** If the marks are farther from what a camera would see, one of them is wrong. */
const OFF = 0.006;

const STEPS: { close?: End; title: string; next: string }[] = [
  { title: 'Pull each yellow box onto its wicket', next: 'Now exactly' },
  { close: 'bowler', title: "Bowler's end: pull the corners", next: 'Now the other end' },
  { close: 'batter', title: "Batter's end: pull the corners", next: 'The corners are right' },
];

interface Props {
  still: { picture: ImageBitmap; time: number; long: number };
  marks: Marks;
  camera: Camera | null;
  place: Place;
  onMarks: (marks: Marks) => void;
  onPlace: (place: Place) => void;
  /** Another picture of the same street, because somebody stands in front of a wicket. */
  onStill: (time: number) => void;
  onDone: () => void;
  onBack: () => void;
}

export function MarkStep(props: Props) {
  const { still, marks, camera, place, onMarks, onPlace, onStill, onDone, onBack } = props;
  const [at, setAt] = useState(0);
  const step = STEPS[at] ?? { title: '', next: '' };
  const { width, height } = still.picture;
  const wrong = camera && camera.off > OFF * Math.max(width, height);
  const last = at === STEPS.length - 1;
  return (
    <div className={styles.step}>
      <h3>
        {at + 1} of {STEPS.length}. {step.title}
      </h3>
      <MarkStreet
        still={still.picture}
        marks={marks}
        camera={camera}
        close={step.close}
        onChange={onMarks}
      />
      {still.long > 0 ? (
        <Moment time={still.time} long={still.long} onChange={onStill} />
      ) : (
        <button type="button" className={`link ${styles.again}`} onClick={() => onStill(0)}>
          Take the picture again
        </button>
      )}
      {last && (
        <p role="status">
          {!camera && 'No camera can see the two wickets like this. Check the corners.'}
          {wrong && 'The corners and the sizes do not fit well. Check both.'}
          {camera && !wrong && 'This fits. In step 1, the dashed lines must lie along the pitch.'}
        </p>
      )}
      <div className={styles.buttons}>
        <button
          type="button"
          className="button strong"
          disabled={last && !camera}
          onClick={() => (last ? onDone() : setAt(at + 1))}
        >
          {step.next}
        </button>
        <button type="button" className="button" onClick={() => (at ? setAt(at - 1) : onBack())}>
          Back
        </button>
      </div>
      <details>
        <summary>Change sizes, length or ball</summary>
        <StreetForm place={place} onChange={onPlace} />
      </details>
    </div>
  );
}

function Moment({
  time,
  long,
  onChange,
}: {
  time: number;
  long: number;
  onChange(t: number): void;
}) {
  const [now, setNow] = useState(time);
  useEffect(() => {
    if (now === time) return;
    const timer = setTimeout(() => onChange(now), 150);
    return () => clearTimeout(timer);
  }, [now, time, onChange]);
  return (
    <label className={styles.moment}>
      Is somebody in front? Choose another moment
      <input
        type="range"
        min={0}
        max={Math.max(0, long - 0.1)}
        step={0.05}
        value={now}
        onChange={(event) => setNow(Number(event.target.value))}
      />
    </label>
  );
}
