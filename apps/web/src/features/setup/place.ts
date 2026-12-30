import type { BallKind, Pair, Rgb, Said, Street, Wicket } from '../../lib/types.ts';

/** What stands at the two ends. In the street that is whatever is there. */
export const THINGS = {
  stumps: { name: 'Three stumps', width: 0.2286, height: 0.711 },
  chair: { name: 'Plastic chair', width: 0.55, height: 0.8 },
  crate: { name: 'Bottle crate', width: 0.4, height: 0.3 },
  brick: { name: 'A brick on its end', width: 0.11, height: 0.22 },
  own: { name: 'Something else', width: 0.4, height: 0.6 },
} as const;
export type Thing = keyof typeof THINGS;

export const BALLS: { name: string; kind: BallKind; colour: string }[] = [
  { name: 'White tape', kind: 'taped', colour: '#ececdf' },
  { name: 'Red tape', kind: 'taped', colour: '#b4232a' },
  { name: 'Tennis ball', kind: 'tennis', colour: '#c8de3c' },
  { name: 'Red cricket ball', kind: 'cricket', colour: '#962224' },
  { name: 'White cricket ball', kind: 'cricket', colour: '#ecece4' },
];

/** How far a length may be wrong, as a part of it. */
export const MEASURED = {
  tape: { name: 'with a tape', error: 0.004 },
  paces: { name: 'in paces', error: 0.04 },
  guess: { name: 'by eye', error: 0.09 },
} as const;

export interface Place {
  bowler: Wicket & { thing: Thing };
  batter: Wicket & { thing: Thing };
  length: number;
  measured: keyof typeof MEASURED;
  ball: number;
}

const { width, height } = THINGS.stumps;
export const USUAL: Place = {
  bowler: { thing: 'stumps', width, height },
  batter: { thing: 'stumps', width, height },
  length: 18,
  measured: 'paces',
  ball: 0,
};

const KEY = 'street-cricket-drs';

/** The same street as last time. */
export function lastPlace(): Place {
  try {
    return { ...USUAL, ...JSON.parse(localStorage.getItem(KEY) ?? '{}') };
  } catch {
    return USUAL;
  }
}

export function keepPlace(place: Place) {
  try {
    localStorage.setItem(KEY, JSON.stringify(place));
  } catch {
    // Then it is asked again next time.
  }
}

/** Corners of both wickets, as parts of the picture: foot left, foot right, top left, top right. */
export type Marks = { bowler: Pair[]; batter: Pair[] };

export function middleOf(marks: Pair[]): Pair {
  const sum = (i: 0 | 1) => marks.reduce((all, mark) => all + mark[i], 0);
  return [sum(0) / marks.length, sum(1) / marks.length];
}

export const FIRST_MARKS: Marks = {
  bowler: [
    [0.45, 0.93],
    [0.55, 0.93],
    [0.45, 0.63],
    [0.55, 0.63],
  ],
  batter: [
    [0.485, 0.56],
    [0.515, 0.56],
    [0.485, 0.47],
    [0.515, 0.47],
  ],
};

export function streetOf(place: Place, marks: Marks, wide: number, high: number): Street {
  const inPixels = (pairs: Pair[]) => pairs.map(([x, y]): Pair => [x * wide, y * high]);
  return {
    length: place.length,
    lengthError: Math.max(0.05, place.length * MEASURED[place.measured].error),
    bowler: { width: place.bowler.width, height: place.bowler.height },
    batter: { width: place.batter.width, height: place.batter.height },
    bowlerMarks: inPixels(marks.bowler),
    batterMarks: inPixels(marks.batter),
    wide,
    high,
  };
}

export function rgbOf(colour: string): Rgb {
  const at = (i: number) => Number.parseInt(colour.slice(i, i + 2), 16);
  return [at(1), at(3), at(5)];
}

export const SAID: Said = { leftHanded: false, triedToPlay: true, batFirst: false };
