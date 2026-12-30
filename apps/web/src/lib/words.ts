import type { Filmed, Judged, Said, Verdict } from './types.ts';

/** From here on it is said as if it were certain. The engine has the same border. */
const SURE = 0.85;

/** Red speaks for out, green saves the batter, yellow is too close. Grey says nothing. */
export type Lamp = 'red' | 'green' | 'yellow' | 'grey';

export interface Row {
  name: string;
  says: string;
  lamp: Lamp;
}

export const ANSWERS = {
  out: 'Out',
  notOut: 'Not out',
  tooClose: 'Too close',
  notSeen: 'Not seen',
} as const;

/** The three rows that everybody knows from television. */
export function rowsOf({ report, verdict }: Judged, said: Said): Row[] {
  const off = said.leftHanded ? 1 : -1;
  const half = report.batter.width / 2;
  const row = (name: string, says: string, lamp: Lamp): Row => ({ name, says, lamp });
  const pitching = () => {
    if (!report.bounce) return row('Pitching', 'Did not pitch', 'grey');
    if (verdict.pitchedOutsideLeg >= SURE) return row('Pitching', 'Outside leg', 'green');
    if (verdict.pitchedOutsideLeg > 1 - SURE) return row('Pitching', 'Too close', 'yellow');
    const outside = report.bounce.x * off > half;
    return row('Pitching', outside ? 'Outside off' : 'In line', 'red');
  };
  const impact = () => {
    if (verdict.metOutsideLeg >= SURE) return row('Impact', 'Outside leg', 'green');
    if (verdict.metOutsideOff >= SURE) {
      return row('Impact', 'Outside off', said.triedToPlay ? 'green' : 'red');
    }
    const inLine = 1 - verdict.metOutsideLeg - verdict.metOutsideOff;
    return inLine >= SURE ? row('Impact', 'In line', 'red') : row('Impact', 'Too close', 'yellow');
  };
  const wickets = () => {
    if (verdict.answer === 'notSeen') return row('Wickets', 'Not seen', 'grey');
    if (report.passed) return row('Wickets', 'Went past', 'green');
    if (verdict.hits >= SURE) return row('Wickets', 'Hitting', 'red');
    return verdict.hits <= 1 - SURE
      ? row('Wickets', 'Missing', 'green')
      : row('Wickets', 'Too close', 'yellow');
  };
  return [pitching(), impact(), wickets()];
}

const percent = (part: number) => `${Math.round(100 * part)}%`;

/** Why, in one sentence. */
export function reasonOf({ report, verdict }: Judged, said: Said): string {
  if (verdict.answer === 'notSeen') {
    return 'The phone lost the ball before or just after it pitched. So nobody can say where it went. Mark the ball by hand, or play on.';
  }
  if (said.batFirst) return 'It touched the bat first, so it cannot be leg before wicket.';
  if (report.passed) return 'The ball went past the wicket and nobody stopped it.';
  if (verdict.answer === 'out') {
    return `${percent(verdict.hits)} of all ways that fit the film hit the wicket, and nothing else saves the batter.`;
  }
  if (verdict.answer === 'tooClose') {
    return `Only ${percent(verdict.out)} of all ways that fit the film are out. That is not enough to change what the umpire says.`;
  }
  if (verdict.pitchedOutsideLeg >= SURE) return 'It pitched outside leg stump. That is never out.';
  if (verdict.metOutsideLeg >= SURE) return 'It met the batter outside leg stump.';
  if (verdict.metOutsideOff >= SURE && said.triedToPlay) {
    return 'It met the batter outside off stump, and the batter tried to play it.';
  }
  if (verdict.hits > 1 - SURE) return 'More than one thing speaks for the batter.';
  const { end, batter } = { end: report.end, batter: report.batter };
  if (end.z > batter.height && Math.abs(end.x) < batter.width / 2) return 'It goes over the top.';
  const side = end.x * (said.leftHanded ? -1 : 1) > 0 ? 'leg' : 'off';
  return `It goes past the wicket on the ${side} side.`;
}

/** What the Laws say about a ball of the made-up street, where everything is known. */
export function truthOf({ truth, street, leftHanded }: Filmed): 'out' | 'notOut' {
  const off = leftHanded ? 1 : -1;
  const half = street.batter.width / 2;
  const pitchedLeg = truth.bounce ? truth.bounce[0] * off < -half : false;
  // The batters of this street always try to play the ball.
  const inLine = Math.abs(truth.impact[0]) <= half;
  return truth.hits && !pitchedLeg && inLine ? 'out' : 'notOut';
}

/** How far the ball would have been from the edge of the wicket. */
export function truthInWords({ truth, street }: Filmed): string {
  const [x, , z] = truth.end;
  const { width, height } = street.batter;
  const cm = (metres: number) => `${Math.max(1, Math.round(Math.abs(metres) * 100))} cm`;
  const [beside, over] = [Math.abs(x) - width / 2, z - height];
  if (truth.hits) return `it would have hit, ${cm(height - z)} below the top`;
  return over > beside
    ? `it would have gone ${cm(over)} over`
    : `it would have missed by ${cm(beside)}`;
}

export function sayVerdict(verdict: Verdict): string {
  return ANSWERS[verdict.answer];
}
