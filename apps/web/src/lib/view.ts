import type { Part } from './types.ts';

/** The part of the picture that is shown, in its pixels. */
export interface View {
  left: number;
  top: number;
  width: number;
  height: number;
}

export const SHAPE = 4 / 3;

/** All of the pitch, a little of the street around it, and always the same shape. */
export function viewOf(part: Part, wide: number, high: number): View {
  const [across, down] = [part.right - part.left, part.bottom - part.top];
  let height = Math.max(across / SHAPE, down) * 1.12;
  height = Math.min(height, high, wide / SHAPE);
  const width = height * SHAPE;
  const inside = (middle: number, size: number, all: number) =>
    Math.round(Math.max(0, Math.min(all - size, middle - size / 2)));
  return {
    left: inside((part.left + part.right) / 2, width, wide),
    top: inside((part.top + part.bottom) / 2, height, high),
    width: Math.floor(width),
    height: Math.floor(height),
  };
}
