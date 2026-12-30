import { useEffect, useRef, useState } from 'react';
import type { Bowled, Frame } from '../../lib/types.ts';
import { ANSWERS, truthInWords, truthOf } from '../../lib/words.ts';
import { Board } from '../replay/Board.tsx';
import { Replay } from '../replay/Replay.tsx';
import { BowlForm } from './BowlForm.tsx';
import styles from './UmpireGame.module.css';
import { useUmpire } from './useUmpire.ts';

/** A link may name a ball, so that friends can umpire the same one. */
const named = Number(new URLSearchParams(location.search).get('ball'));
const FIRST = Number.isInteger(named) && named > 0 ? named : 11;

const times = (count: number) => (count === 1 ? 'once' : `${count} times`);

const newSeed = () => 1 + Math.floor(Math.random() * 99_998);

export function UmpireGame() {
  const { delivery, failed, bowl } = useUmpire(FIRST);
  const [called, setCalled] = useState<'out' | 'notOut'>();
  const [score, setScore] = useState({ balls: 0, you: 0, phone: 0, open: 0 });
  const [copied, setCopied] = useState(false);

  const next = (bowled?: Bowled) => {
    setCalled(undefined);
    setCopied(false);
    bowl(newSeed(), bowled);
  };

  const truth = delivery && truthOf(delivery.filmed);
  const call = (answer: 'out' | 'notOut') => {
    if (!delivery) return;
    setCalled(answer);
    const right = (one?: string) => Number(one === truth);
    const said = delivery.judged?.verdict.answer;
    const sure = said === 'out' || said === 'notOut';
    setScore(({ balls, you, phone, open }) => ({
      balls: balls + 1,
      you: you + right(answer),
      phone: phone + right(said),
      open: open + Number(!sure),
    }));
  };

  if (failed) {
    return (
      <p className={styles.wait}>
        This browser cannot run the made-up street. A newer Chrome, Edge, Firefox or Safari can.
      </p>
    );
  }
  if (!delivery) return <p className={styles.wait}>The bowler walks back to the mark…</p>;

  const { frames, view, judged, done, said, filmed, seed } = delivery;
  const decided = done && called;
  return (
    <div className={styles.game}>
      <div className={styles.screen}>
        {done ? (
          <Replay
            key={called ? 'way' : 'film'}
            frames={frames}
            view={view}
            report={called ? judged?.report : undefined}
          />
        ) : (
          <Live frame={frames.at(-1)} />
        )}
        {!decided && (
          <div className={styles.call}>
            <h2>{done ? 'You are the umpire. Out?' : 'Watch the ball…'}</h2>
            <button type="button" disabled={!done} data-call="out" onClick={() => call('out')}>
              Out
            </button>
            <button type="button" disabled={!done} data-call="not" onClick={() => call('notOut')}>
              Not out
            </button>
          </div>
        )}
      </div>
      {decided && (
        <div className={styles.after}>
          {judged ? (
            <Board judged={judged} said={said} />
          ) : (
            <p>The phone did not find the ball in this film.</p>
          )}
          <div className={styles.truth}>
            <h2 className={styles.known}>
              The truth: {ANSWERS[truth === 'out' ? 'out' : 'notOut'].toLowerCase()}
            </h2>
            <p>
              This street is drawn by the computer, so here the truth is known:{' '}
              {truthInWords(filmed)}. You said {ANSWERS[called].toLowerCase()}.
            </p>
            <p className={styles.score}>
              Right of {score.balls}: you <strong>{score.you}</strong>, phone{' '}
              <strong>{score.phone}</strong>
              {score.open > 0 && `. The phone gave no answer ${times(score.open)}.`}
            </p>
            <div className={styles.buttons}>
              <button type="button" className="button strong" onClick={() => next()}>
                Next ball
              </button>
              <button
                type="button"
                className="button"
                onClick={async () => {
                  await navigator.clipboard.writeText(`${location.origin}/?ball=${seed}`);
                  setCopied(true);
                }}
              >
                {copied ? 'Link copied' : 'Copy a link to this ball'}
              </button>
            </div>
          </div>
        </div>
      )}
      <BowlForm start={filmed.bowled} onBowl={next} />
    </div>
  );
}

/** The newest picture, while the film is still being drawn. */
function Live({ frame }: { frame?: Frame }) {
  const canvas = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    if (frame) canvas.current?.getContext('2d')?.drawImage(frame.picture, 0, 0, 960, 720);
  }, [frame]);
  return (
    <canvas ref={canvas} width={960} height={720} className={styles.live}>
      A bowler runs up in a street.
    </canvas>
  );
}
