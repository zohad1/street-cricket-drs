import { useEffect, useRef, useState } from 'react';
import { SAID } from '../setup/place.ts';
import styles from './FilmView.module.css';
import { Ring } from './Ring.ts';
import { type Appeal, type Match, MOVED } from './useMatch.ts';
import { eachPicture, pictureOf, seconds } from './video.ts';

/** So long before and after the ball leaves the hand is looked at. */
const BEFORE = 1;
const AFTER = 1.9;
const SLOW = [1, 2, 4, 8];

interface Props {
  match: Match;
  /** Address of the film. */
  film: string;
  /** Where the film stands at first. */
  start: number;
  onAppeal: (appeal: Appeal) => void;
  onMark: () => void;
}

/** A film from the phone's own camera, which may have more pictures a second than a page gets. */
export function FilmView({ match, film, start, onAppeal, onMark }: Props) {
  const video = useRef<HTMLVideoElement>(null);
  const [slow, setSlow] = useState(1);
  const [done, setDone] = useState<number>();
  const stopped = useRef(false);
  const { engine, view, watch, judge } = match;

  useEffect(() => {
    stopped.current = false;
    return () => {
      stopped.current = true;
    };
  }, []);

  const ready = () => {
    if (video.current) video.current.currentTime = start;
  };

  const look = async () => {
    const element = video.current;
    if (!element || !view) return;
    const middle = element.currentTime;
    const from = Math.max(0, middle - BEFORE * slow);
    const to = Math.min(element.duration, middle + AFTER * slow);
    const ring = new Ring();
    const moved: number[] = [];
    setDone(0);
    element.pause();
    await watch();
    element.currentTime = from;
    await new Promise((ready) => element.addEventListener('seeked', ready, { once: true }));
    // Slower than it was filmed, so that no picture is left out.
    element.playbackRate = 0.5;
    const pictures = eachPicture(element, async (time) => {
      if (time > to || stopped.current) return;
      try {
        const looked = await engine().look(await pictureOf(element), time / slow, view);
        ring.add(looked);
        moved.push(looked.moved);
        setDone((time - from) / (to - from));
      } catch {
        // The page was left.
      }
    });
    await element.play().catch(() => undefined);
    while (element.currentTime < to && !element.ended && !stopped.current) {
      if (engine().behind > 3) {
        element.pause();
        while (engine().behind > 0) await seconds(0.01);
      }
      // The browser also stops a film, for example if somebody looks at another page.
      if (element.paused) await element.play().catch(() => seconds(0.2));
      await seconds(0.02);
    }
    element.pause();
    pictures.stop();
    while (engine().behind > 0) await seconds(0.01);
    element.playbackRate = 1;
    element.currentTime = middle;
    if (stopped.current) return ring.clear();
    // Only one moment may be a hand in front of the phone.
    const middleOne = moved.sort((a, b) => a - b)[Math.floor(moved.length / 2)] ?? 0;
    const wasMoved = middleOne >= MOVED * Math.max(element.videoWidth, element.videoHeight);
    const { frames, moments } = ring.take();
    onAppeal(await judge({ frames, moments, marks: [], met: null, said: SAID, moved: wasMoved }));
  };

  return (
    <div className={styles.film}>
      <video
        ref={video}
        src={film}
        onLoadedMetadata={ready}
        controls={done === undefined}
        muted
        playsInline
      />
      <div className={styles.under}>
        <p>Stop the film when the ball leaves the bowler's hand.</p>
        <label>
          The film is{' '}
          <select value={slow} onChange={(event) => setSlow(Number(event.target.value))}>
            {SLOW.map((times) => (
              <option key={times} value={times}>
                {times === 1 ? 'as fast as it was' : `${times} times slower`}
              </option>
            ))}
          </select>
        </label>
        <div className={styles.buttons}>
          <button
            type="button"
            className="button strong"
            onClick={look}
            disabled={done !== undefined || !view}
          >
            {done === undefined
              ? 'Judge this ball'
              : `Looking at each picture, ${Math.round(100 * Math.min(1, done))}%`}
          </button>
          <button type="button" className="button" onClick={onMark} disabled={done !== undefined}>
            Mark the wickets again
          </button>
        </div>
      </div>
    </div>
  );
}
