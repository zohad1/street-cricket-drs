import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { Engine } from '../../lib/engine.ts';
import type { Camera, Frame, Judged, Moment, Said, Spot, Street } from '../../lib/types.ts';
import { type View, viewOf } from '../../lib/view.ts';
import { BALLS, rgbOf } from '../setup/place.ts';

/** One appeal: the film of the ball, and what the engine says to it. */
export interface Appeal {
  frames: Frame[];
  moments: Moment[];
  /** The ball, marked by hand. */
  marks: Spot[];
  /** When it met the batter, if somebody said so. */
  met: number | null;
  said: Said;
  judged: Judged | null;
  /** The phone was moved after the wickets were marked, so the answer may be wrong. */
  moved: boolean;
}

/** So many pixels of a picture that is 1280 wide are one. At the far wicket that is 5 cm. */
export const MOVED = 2 / 1280;

/** The engine, and the street it looks at. */
export function useMatch(street: Street | undefined, ball: number, still?: ImageBitmap) {
  const engine = useRef<Engine>(undefined);
  const [camera, setCamera] = useState<Camera | null>(null);
  const { kind, colour } = BALLS[ball] ?? { kind: 'taped', colour: '#ececdf' };

  const get = useCallback(() => {
    engine.current ??= new Engine();
    return engine.current;
  }, []);

  useEffect(
    () => () => {
      engine.current?.stop();
      engine.current = undefined;
    },
    [],
  );

  // While a corner is pulled, the last answer is the one that counts.
  useEffect(() => {
    if (!street) return;
    let late = false;
    const timer = setTimeout(async () => {
      const found = await get()
        .ask('camera', street)
        .catch(() => null);
      if (!late) setCamera(found);
    }, 120);
    return () => {
      late = true;
      clearTimeout(timer);
    };
  }, [street, get]);

  const view: View | undefined = useMemo(
    () => (street && camera ? viewOf(camera.part, street.wide, street.high) : undefined),
    [street, camera],
  );

  /** Begins to learn the street anew. */
  const watch = useCallback(async () => {
    if (!street || !camera || !still) return;
    const long = Math.max(street.wide, street.high);
    await get().ask('watch', { part: camera.part, long, ball: rgbOf(colour) });
    await get().mark(await createImageBitmap(still));
  }, [street, camera, still, colour, get]);

  const judge = useCallback(
    async (appeal: Omit<Appeal, 'judged'>): Promise<Appeal> => {
      if (!street) return { ...appeal, judged: null };
      const { moments, marks, met, said } = appeal;
      const seen = marks.length ? { marks } : { moments };
      const judged = await get().ask('judge', { street, ball: kind, ...seen, met, said });
      return { ...appeal, judged };
    },
    [street, kind, get],
  );

  return { engine: get, camera, view, watch, judge };
}

export type Match = ReturnType<typeof useMatch>;
