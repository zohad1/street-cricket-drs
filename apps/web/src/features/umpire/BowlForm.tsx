import { type FormEvent, useState } from 'react';
import type { Bowled } from '../../lib/types.ts';
import styles from './BowlForm.module.css';

const side = (value: number, unit: string, digits = 0) => {
  if (Math.abs(value) < 0.005) return 'none';
  return `${Math.abs(value).toFixed(digits)} ${unit} to the ${value < 0 ? 'left' : 'right'}`;
};

const SLIDERS = [
  { name: 'pace', label: 'Pace', min: 50, max: 120, step: 1, say: (v: number) => `${v} km/h` },
  {
    name: 'short',
    label: 'Pitches before the wicket',
    min: 2.4,
    max: 8,
    step: 0.1,
    say: (v: number) => `${v.toFixed(1)} m`,
  },
  {
    name: 'line',
    label: 'Beside the middle',
    min: -0.4,
    max: 0.4,
    step: 0.01,
    say: (v: number) => side(v * 100, 'cm'),
  },
  {
    name: 'swing',
    label: 'Swing in the air',
    min: -2,
    max: 2,
    step: 0.1,
    say: (v: number) => side(v, 'm/s²', 1),
  },
  {
    name: 'turn',
    label: 'Turn off the ground',
    min: -2,
    max: 2,
    step: 0.1,
    say: (v: number) => side(v, 'm/s', 1),
  },
] as const;

/** Bowl a ball of your own. */
export function BowlForm({ start, onBowl }: { start: Bowled; onBowl: (bowled: Bowled) => void }) {
  const [mine, setMine] = useState({ pace: 85, short: 4.5, line: 0, swing: 0, turn: 0 });
  const send = (event: FormEvent) => {
    event.preventDefault();
    onBowl({ ...start, ...mine });
  };
  return (
    <details className={styles.own}>
      <summary>Bowl a ball of your own</summary>
      <form onSubmit={send}>
        {SLIDERS.map(({ name, label, say, ...range }) => (
          <label key={name}>
            <span>{label}</span>
            <b>{say(mine[name])}</b>
            <input
              type="range"
              {...range}
              value={mine[name]}
              onChange={(event) => setMine({ ...mine, [name]: Number(event.target.value) })}
            />
          </label>
        ))}
        <button type="submit" className="button">
          Bowl it
        </button>
      </form>
    </details>
  );
}
