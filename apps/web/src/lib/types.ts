/** The same shapes as in the engine. See `crates/drs`. */

export type Pair = [number, number];
export type Rgb = [number, number, number];
export type BallKind = 'taped' | 'tennis' | 'cricket';

export interface Wicket {
  width: number;
  height: number;
}

export interface Street {
  length: number;
  lengthError: number;
  bowler: Wicket;
  batter: Wicket;
  /** Foot left, foot right, top left, top right. */
  bowlerMarks: Pair[];
  batterMarks: Pair[];
  wide: number;
  high: number;
}

export interface Part {
  left: number;
  top: number;
  right: number;
  bottom: number;
}

export interface Camera {
  place: [number, number, number];
  length: number;
  zoom: number;
  /** How many pixels the marks are beside what the camera would see. */
  off: number;
  part: Part;
  bowler: Pair[];
  batter: Pair[];
}

export interface Spot {
  time: number;
  u: number;
  v: number;
  /** Nothing, if a finger marked it. */
  radius: number;
  alike: number;
}

export interface Moment {
  time: number;
  spots: Spot[];
}

export interface Point {
  time: number;
  x: number;
  y: number;
  z: number;
  u: number;
  v: number;
}

export interface Report {
  spots: Spot[];
  path: Point[];
  bounce: Point | null;
  impact: Point;
  end: Point;
  passed: boolean;
  lost: boolean;
  speed: number;
  tries: { bounce: number | null; impact: number; end: Pair }[];
  off: number;
  length: number;
  batter: Wicket;
  ballRadius: number;
}

export type Answer = 'out' | 'notOut' | 'tooClose' | 'notSeen';

export interface Verdict {
  answer: Answer;
  out: number;
  hits: number;
  pitchedOutsideLeg: number;
  metOutsideOff: number;
  metOutsideLeg: number;
}

export interface Said {
  leftHanded: boolean;
  triedToPlay: boolean;
  batFirst: boolean;
}

export interface Judged {
  report: Report;
  verdict: Verdict;
}

export interface Bowled {
  pace: number;
  short: number;
  line: number;
  turn: number;
  swing: number;
  hand: number;
  high: number;
  around: boolean;
  met: number;
  bounce: number;
  grip: number;
}

export interface Filmed {
  count: number;
  release: number;
  met: number;
  street: Street;
  truth: {
    speed: number;
    bounce: [number, number, number] | null;
    impact: [number, number, number];
    end: [number, number, number];
    hits: boolean;
  };
  bowled: Bowled;
  leftHanded: boolean;
  ball: Rgb;
}

/** One picture that is kept for the replay. */
export interface Frame {
  time: number;
  picture: ImageBitmap;
}

/** What the engine can be asked, and what it answers. */
export interface Questions {
  camera: { ask: Street; answer: Camera | null };
  watch: { ask: { part: Part; long: number; ball: Rgb }; answer: null };
  judge: {
    ask: {
      street: Street;
      ball: BallKind;
      moments?: Moment[];
      marks?: Spot[];
      met: number | null;
      said: Said;
    };
    answer: Judged | null;
  };
  decide: { ask: { report: Report; said: Said }; answer: Verdict };
  bowl: {
    ask: { seed: number; bowled?: Bowled; look: Partial<Record<string, unknown>> };
    answer: Filmed | null;
  };
}
