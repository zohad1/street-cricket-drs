import { useRef, useState } from 'react';
import type { Said } from '../../lib/types.ts';
import { Board } from '../replay/Board.tsx';
import { Replay } from '../replay/Replay.tsx';
import { HandMarks } from './HandMarks.tsx';
import styles from './Result.module.css';
import type { Appeal, Match } from './useMatch.ts';

const QUESTIONS: { name: keyof Said; says: string }[] = [
  { name: 'triedToPlay', says: 'The batter tried to play the ball' },
  { name: 'batFirst', says: 'It touched the bat first' },
  { name: 'leftHanded', says: 'The batter is left-handed' },
];

interface Props {
  appeal: Appeal;
  match: Match;
  onChange: (appeal: Appeal) => void;
  onNext: () => void;
}

export function Result({ appeal, match, onChange, onNext }: Props) {
  const [marking, setMarking] = useState(false);
  const last = useRef(appeal.said);
  const { frames, judged, said, moved } = appeal;
  const { view, engine, judge } = match;
  if (!view) return null;

  const answer = async (name: keyof Said, yes: boolean) => {
    const next = { ...said, [name]: yes };
    last.current = next;
    // The tick is there at once. The decision follows, on a slow phone a little later.
    onChange({ ...appeal, said: next });
    if (!judged) return;
    const verdict = await engine().ask('decide', { report: judged.report, said: next });
    if (last.current === next) onChange({ ...appeal, said: next, judged: { ...judged, verdict } });
  };

  if (marking) {
    return (
      <HandMarks
        frames={frames}
        view={view}
        onDone={async (marks, met) => {
          setMarking(false);
          onChange(await judge({ ...appeal, marks, met }));
        }}
      />
    );
  }
  return (
    <div className={styles.result}>
      <div className={styles.film}>
        <Replay frames={frames} view={view} report={judged?.report} dots />
        <fieldset>
          <legend>What only you can know</legend>
          {QUESTIONS.map(({ name, says }) => (
            <label key={name}>
              <input
                type="checkbox"
                checked={said[name]}
                onChange={(event) => answer(name, event.target.checked)}
              />
              {says}
            </label>
          ))}
        </fieldset>
      </div>
      <div className={styles.side}>
        {moved && (
          <p role="alert" className={styles.moved}>
            The phone was moved after you marked the wickets, so this may be wrong. Mark them again.
          </p>
        )}
        {judged ? (
          <Board judged={judged} said={said} />
        ) : (
          <div className={styles.none}>
            <h2>I did not find the ball</h2>
            <p>
              Nothing in these pictures flies like a bowled ball. Often something hides it, or its
              colour is another one than you said. You can show me where it is.
            </p>
          </div>
        )}
        <div className={styles.buttons}>
          <button type="button" className="button strong" onClick={onNext}>
            Next ball
          </button>
          <button type="button" className="button" onClick={() => setMarking(true)}>
            Mark the ball by hand
          </button>
        </div>
      </div>
    </div>
  );
}
