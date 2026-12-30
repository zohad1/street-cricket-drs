import { useCallback, useEffect, useRef, useState } from 'react';
import { Engine } from '../../lib/engine.ts';
import type { Bowled, Filmed, Frame, Judged, Moment, Said } from '../../lib/types.ts';
import { type View, viewOf } from '../../lib/view.ts';

const LOOK = { wide: 1280, high: 720, rate: 30, packed: false };
/** So long before the ball leaves the hand the film begins. */
const BEFORE = 0.6;
/** In the first pictures the engine only learns the empty street. */
const LEARN = 6;

export interface Delivery {
  seed: number;
  filmed: Filmed;
  frames: Frame[];
  view: View;
  said: Said;
  /** All pictures are there, and the phone has decided. */
  done: boolean;
  judged: Judged | null;
}

export interface Umpire {
  delivery?: Delivery;
  failed: boolean;
  bowl(seed: number, bowled?: Bowled): void;
}

/** Bowls balls in the made-up street, films them, and lets the engine judge each of them. */
export function useUmpire(first: number): Umpire {
  const [delivery, setDelivery] = useState<Delivery>();
  const [failed, setFailed] = useState(false);
  const engine = useRef<Engine>(undefined);
  const turn = useRef(0);

  const bowl = useCallback(async (seed: number, bowled?: Bowled) => {
    const mine = ++turn.current;
    // A new engine, because the old one may still draw the last ball.
    engine.current?.stop();
    const now = new Engine();
    engine.current = now;
    try {
      const look = { ...LOOK, leftHanded: seed % 3 === 0 };
      const filmed = await now.ask('bowl', { seed, bowled, look });
      if (!filmed) throw new Error('This ball does not arrive.');
      const camera = await now.ask('camera', filmed.street);
      if (!camera) throw new Error('There is no such place for a phone.');
      const view = viewOf(camera.part, LOOK.wide, LOOK.high);
      await now.ask('watch', { part: camera.part, long: LOOK.wide, ball: filmed.ball });
      const said = { leftHanded: filmed.leftHanded, triedToPlay: true, batFirst: false };
      const frames: Frame[] = [];
      const moments: Moment[] = [];
      const start = Math.floor((filmed.release - BEFORE) * LOOK.rate);
      for (let i = start; i < filmed.count; i++) {
        const { time, picture, spots } = await now.shot(i, view);
        frames.push({ time, picture });
        if (i >= start + LEARN) moments.push({ time, spots });
        if (mine !== turn.current) return;
        const rest = { done: false, judged: null };
        setDelivery({ seed, filmed, view, said, frames: [...frames], ...rest });
      }
      const ask = { street: filmed.street, ball: 'taped', moments, met: null, said } as const;
      const judged = await now.ask('judge', ask);
      if (mine === turn.current) {
        setDelivery({ seed, filmed, view, said, frames, done: true, judged });
      }
    } catch (error) {
      if (mine !== turn.current) return;
      console.error(error);
      setFailed(true);
    }
  }, []);

  useEffect(() => {
    bowl(first);
    return () => {
      turn.current++;
      engine.current?.stop();
    };
  }, [bowl, first]);

  return { delivery, failed, bowl };
}
