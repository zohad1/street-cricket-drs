import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { ANSWERS } from '../../lib/words.ts';
import { MarkStep } from '../setup/MarkStep.tsx';
import { FIRST_MARKS, keepPlace, lastPlace, type Marks, streetOf, USUAL } from '../setup/place.ts';
import { Sketch } from '../setup/Sketch.tsx';
import { StreetForm } from '../setup/StreetForm.tsx';
import { FilmView } from './FilmView.tsx';
import { LiveView } from './LiveView.tsx';
import styles from './MyStreet.module.css';
import { Result } from './Result.tsx';
import { forget } from './Ring.ts';
import sample from './sample.json';
import {
  close,
  fromCamera,
  fromFilm,
  type Source,
  type Still,
  sampleFilm,
  stillOf,
} from './source.ts';
import { type Appeal, useMatch } from './useMatch.ts';

/** Your own street: say what stands there, mark it in the picture, and appeal. */
export function MyStreet() {
  const [place, setPlace] = useState(lastPlace);
  const [marks, setMarks] = useState<Marks>(FIRST_MARKS);
  const [source, setSource] = useState<Source>();
  const [still, setStill] = useState<Still>();
  const [marked, setMarked] = useState(false);
  const [appeal, setAppeal] = useState<Appeal>();
  const [answers, setAnswers] = useState<string[]>([]);
  const [problem, setProblem] = useState<string>();
  const open = useRef<Source>(undefined);

  const street = useMemo(
    () => still && streetOf(place, marks, still.picture.width, still.picture.height),
    [place, marks, still],
  );
  const match = useMatch(street, place.ball, still?.picture);

  useEffect(() => {
    if (source && !(source.kind === 'film' && source.sample)) keepPlace(place);
  }, [place, source]);
  useEffect(
    () => () => {
      if (open.current) close(open.current);
    },
    [],
  );

  const start = async (get: () => Source | Promise<Source>, sorry: string) => {
    setProblem(undefined);
    try {
      const next = await get();
      if (open.current) close(open.current);
      open.current = next;
      setStill(await stillOf(next, next.kind === 'film' && next.sample ? sample.release : 0));
      setSource(next);
      setMarked(false);
    } catch {
      setProblem(sorry);
    }
  };
  const startSample = async () => {
    const { bowler, batter, length } = sample;
    setPlace({
      ...USUAL,
      bowler: { thing: 'stumps', ...bowler },
      batter: { thing: 'stumps', ...batter },
      length,
      measured: 'tape',
    });
    setMarks(sample.marks as Marks);
    await start(sampleFilm, 'This browser cannot play the sample film.');
  };
  const another = useCallback(
    async (time: number) => {
      if (!source) return;
      // The old picture is still good if there is no new one.
      const next = await stillOf(source, time).catch(() => undefined);
      if (next) setStill(next);
    },
    [source],
  );
  const markAgain = () => {
    if (source?.kind === 'camera') another(0);
    setMarked(false);
  };
  const stop = () => {
    if (open.current) close(open.current);
    open.current = undefined;
    setSource(undefined);
    setStill(undefined);
  };
  const nextBall = () => {
    if (appeal) {
      const answer = appeal.judged ? ANSWERS[appeal.judged.verdict.answer] : 'Ball not found';
      setAnswers([...answers, answer]);
      forget(appeal.frames);
    }
    setAppeal(undefined);
  };

  if (!source || !still) {
    return (
      <div className={styles.step}>
        <Sketch />
        <StreetForm place={place} onChange={setPlace} />
        <div className={styles.buttons}>
          <button
            type="button"
            className="button strong"
            onClick={() =>
              start(fromCamera, 'The camera did not open. Allow it for this page, then try again.')
            }
          >
            Open the camera
          </button>
          <label className="button">
            Open a film
            <input
              type="file"
              accept="video/*"
              className="hidden"
              onChange={(event) => {
                const file = event.target.files?.[0];
                event.target.value = '';
                if (file) start(() => fromFilm(file), 'This browser cannot play that film.');
              }}
            />
          </label>
          <button type="button" className="link" onClick={startSample}>
            Try it with a sample film
          </button>
        </div>
        <p className="quiet">Pictures stay on this phone. This page has nowhere to send them.</p>
        {problem && <p role="alert">{problem}</p>}
      </div>
    );
  }

  if (!marked) {
    return (
      <MarkStep
        still={still}
        marks={marks}
        camera={match.camera}
        place={place}
        onMarks={setMarks}
        onPlace={setPlace}
        onStill={another}
        onDone={() => setMarked(true)}
        onBack={stop}
      />
    );
  }

  return (
    <div className={styles.step}>
      {appeal ? (
        <Result appeal={appeal} match={match} onChange={setAppeal} onNext={nextBall} />
      ) : source.kind === 'camera' ? (
        <LiveView match={match} stream={source.stream} onAppeal={setAppeal} onMark={markAgain} />
      ) : (
        <FilmView
          match={match}
          film={source.film}
          start={source.sample ? sample.release : 0}
          onAppeal={setAppeal}
          onMark={markAgain}
        />
      )}
      {answers.length > 0 && (
        <section>
          <h3>Decisions today</h3>
          <ol className={styles.answers}>
            {answers.map((answer, i) => (
              // Answers are only ever added at the end.
              <li key={i}>{answer}</li>
            ))}
          </ol>
        </section>
      )}
      <button type="button" className={`link ${styles.stop}`} onClick={stop}>
        {source.kind === 'camera' ? 'Close the camera' : 'Close the film'}
      </button>
    </div>
  );
}
