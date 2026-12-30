import { useEffect, useRef, useState } from 'react';
import { SAID } from '../setup/place.ts';
import styles from './LiveView.module.css';
import { Ring } from './Ring.ts';
import { type Appeal, type Match, MOVED } from './useMatch.ts';
import { eachPicture, pictureOf } from './video.ts';

/** Somebody who runs past the phone must not count. */
const PATIENCE = 25;

interface Props {
  match: Match;
  stream: MediaStream;
  onAppeal: (appeal: Appeal) => void;
  onMark: () => void;
}

/** The camera, and one large button for the appeal. */
export function LiveView({ match, stream, onAppeal, onMark }: Props) {
  const video = useRef<HTMLVideoElement>(null);
  const ring = useRef(new Ring());
  const [rate, setRate] = useState(0);
  const [moved, setMoved] = useState(false);
  const [busy, setBusy] = useState(false);
  const { engine, view, watch, judge } = match;

  useEffect(() => {
    const element = video.current;
    if (!element || !view) return;
    const kept = ring.current;
    const wide = Math.max(stream.getVideoTracks()[0]?.getSettings().width ?? 1280, 1280);
    element.srcObject = stream;
    let [stopped, strange] = [false, 0];
    let times: number[] = [];
    let pictures: { stop: () => void } | undefined;
    const start = async () => {
      await watch();
      await element.play();
      if (stopped) return;
      pictures = eachPicture(element, async (time) => {
        // A slow phone leaves out pictures, and never falls behind.
        if (engine().behind > 2) return;
        try {
          const looked = await engine().look(await pictureOf(element), time, view);
          if (stopped) return looked.picture.close();
          kept.add(looked);
          strange = looked.moved >= MOVED * wide ? strange + 1 : 0;
          setMoved(strange > PATIENCE);
          times = [...times.filter((one) => one > time - 1), time];
          setRate(times.length);
        } catch {
          // The page was left, or the camera went away.
        }
      });
    };
    start().catch(() => undefined);
    return () => {
      stopped = true;
      pictures?.stop();
      kept.clear();
    };
  }, [stream, view, watch, engine]);

  const appeal = async () => {
    setBusy(true);
    const { frames, moments } = ring.current.take();
    onAppeal(await judge({ frames, moments, marks: [], met: null, said: SAID, moved }));
  };

  return (
    <div className={styles.live}>
      <video ref={video} muted playsInline aria-label="What the camera sees" />
      <div className={styles.bar}>
        <p>
          {moved ? (
            <strong>The phone moved. Mark the wickets again.</strong>
          ) : (
            <>Watching. {rate > 0 && `${rate} pictures a second.`}</>
          )}
        </p>
        <button type="button" className={styles.mark} onClick={onMark}>
          Mark the wickets again
        </button>
      </div>
      <button type="button" className={styles.appeal} onClick={appeal} disabled={busy || rate < 5}>
        {busy ? 'Looking…' : 'Howzat!'}
      </button>
    </div>
  );
}
