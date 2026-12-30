/// <reference lib="webworker" />
import wasm from './engine.wasm?url';
import type { Moment, Part, Questions, Spot } from './types.ts';
import type { View } from './view.ts';

interface Exports {
  memory: WebAssembly.Memory;
  room(length: number): number;
  give_back(at: number, length: number): void;
  answer(at: number, length: number): number;
  look(at: number, length: number, time: number): number;
  mark(at: number, length: number): number;
  shot(i: number): number;
}

export type Order =
  | { id: number; kind: 'ask'; name: keyof Questions; ask: unknown }
  /** Look at a picture of the camera or of a film, and keep a small copy for the replay. */
  | { id: number; kind: 'look'; picture: ImageBitmap | VideoFrame; time: number; view: View }
  /** The picture in which the wickets were marked. If the phone is moved later, that is noticed. */
  | { id: number; kind: 'mark'; picture: ImageBitmap }
  /** Draw a picture of the made-up street, and look at it. */
  | { id: number; kind: 'shot'; i: number; view: View };

export interface Looked extends Moment {
  /** How many pixels the phone was moved since the wickets were marked. */
  moved: number;
  picture: ImageBitmap;
}

const engine = (async () => {
  const bytes = await (await fetch(wasm)).arrayBuffer();
  const { instance } = await WebAssembly.instantiate(bytes);
  return instance.exports as unknown as Exports;
})();

const text = new TextDecoder();

function take({ memory, give_back }: Exports, at: number): Uint8Array<ArrayBuffer> {
  const length = new DataView(memory.buffer).getUint32(at, true);
  const bytes = new Uint8Array(memory.buffer).slice(at + 4, at + 5 + length);
  give_back(at, length + 5);
  if (bytes[0] === 1) throw new Error(text.decode(bytes.subarray(1)));
  return bytes.subarray(1);
}

let part: Part | undefined;
let room = { at: 0, length: 0 };
const canvas = new OffscreenCanvas(32, 32);
const pencil = canvas.getContext('2d', { willReadFrequently: true });

function ask(engine: Exports, name: keyof Questions, ask: unknown): unknown {
  const question = new TextEncoder().encode(JSON.stringify({ name, ask }));
  const at = engine.room(question.length);
  new Uint8Array(engine.memory.buffer, at, question.length).set(question);
  const answer = JSON.parse(text.decode(take(engine, engine.answer(at, question.length))));
  if (name === 'watch') {
    ({ part } = ask as Questions['watch']['ask']);
    canvas.width = part.right - part.left;
    canvas.height = part.bottom - part.top;
  }
  return answer;
}

function put(engine: Exports, pixels: Uint8ClampedArray) {
  if (room.length !== pixels.length) {
    if (room.length) engine.give_back(room.at, room.length);
    room = { at: engine.room(pixels.length), length: pixels.length };
  }
  new Uint8Array(engine.memory.buffer, room.at, room.length).set(pixels);
}

function look(engine: Exports, pixels: Uint8ClampedArray, time: number) {
  put(engine, pixels);
  const found = take(engine, engine.look(room.at, room.length, time));
  return JSON.parse(text.decode(found)) as { spots: Spot[]; moved: number };
}

/** The pixels of the part with the pitch. */
function pixelsOf(picture: ImageBitmap | VideoFrame): Uint8ClampedArray {
  if (!part || !pencil) throw new Error('Nobody said where to look.');
  const { width, height } = canvas;
  pencil.drawImage(picture, part.left, part.top, width, height, 0, 0, width, height);
  return pencil.getImageData(0, 0, width, height).data;
}

function mark(engine: Exports, picture: ImageBitmap): null {
  put(engine, pixelsOf(picture));
  take(engine, engine.mark(room.at, room.length));
  picture.close();
  return null;
}

/** For the replay, only the part with the ball is kept, and not larger than it is shown. */
function cut(picture: ImageBitmapSource, { left, top, width, height }: View) {
  const small = Math.min(1, 800 / width);
  return createImageBitmap(picture, left, top, width, height, {
    resizeWidth: Math.round(width * small),
    resizeHeight: Math.round(height * small),
    resizeQuality: 'medium',
  });
}

async function seen(engine: Exports, order: Extract<Order, { kind: 'look' }>): Promise<Looked> {
  const { picture, time, view } = order;
  const found = look(engine, pixelsOf(picture), time);
  const copy = await cut(picture, view);
  picture.close();
  return { ...found, time, picture: copy };
}

async function shot(engine: Exports, i: number, view: View): Promise<Looked> {
  const bytes = take(engine, engine.shot(i));
  const time = new DataView(bytes.buffer, bytes.byteOffset).getFloat64(0, true);
  const high = Math.sqrt((((bytes.length - 8) / 4) * 9) / 16);
  const all = new ImageData(new Uint8ClampedArray(bytes.slice(8).buffer), (high * 16) / 9);
  if (!part || !pencil) throw new Error('Nobody said where to look.');
  const { width, height } = canvas;
  pencil.putImageData(all, -part.left, -part.top);
  const found = look(engine, pencil.getImageData(0, 0, width, height).data, time);
  return { ...found, time, picture: await cut(all, view) };
}

async function follow(order: Order): Promise<unknown> {
  const ready = await engine;
  if (order.kind === 'ask') return ask(ready, order.name, order.ask);
  if (order.kind === 'mark') return mark(ready, order.picture);
  return order.kind === 'shot' ? shot(ready, order.i, order.view) : seen(ready, order);
}

// One after another, because each picture is compared with the ones before it.
let last: Promise<unknown> = Promise.resolve();

self.onmessage = ({ data }: MessageEvent<Order>) => {
  last = last.then(async () => {
    try {
      const done = await follow(data);
      const pictures = done && typeof done === 'object' && 'picture' in done ? [done.picture] : [];
      self.postMessage({ id: data.id, done }, pictures as Transferable[]);
    } catch (error) {
      if ('picture' in data) data.picture.close();
      self.postMessage({ id: data.id, error: error instanceof Error ? error.message : `${error}` });
    }
  });
};
