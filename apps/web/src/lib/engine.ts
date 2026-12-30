import type { Looked, Order } from './engine.worker.ts';
import type { Questions } from './types.ts';
import type { View } from './view.ts';

type Waiting = { done(value: unknown): void; failed(error: Error): void };
type NewOrder = Order extends infer One ? (One extends Order ? Omit<One, 'id'> : never) : never;

/** The engine works in its own thread, so that the page never waits for it. */
export class Engine {
  #worker = new Worker(new URL('./engine.worker.ts', import.meta.url), { type: 'module' });
  #waiting = new Map<number, Waiting>();
  #next = 0;

  constructor() {
    this.#worker.onmessage = ({ data }: MessageEvent) => {
      const waiting = this.#waiting.get(data.id);
      this.#waiting.delete(data.id);
      if (data.error) waiting?.failed(new Error(data.error));
      else waiting?.done(data.done);
    };
  }

  /** How many orders are not done. A live camera leaves out pictures when there are too many. */
  get behind(): number {
    return this.#waiting.size;
  }

  #order<T>(order: NewOrder, give: Transferable[] = []): Promise<T> {
    const id = this.#next++;
    return new Promise<T>((done, failed) => {
      this.#waiting.set(id, { done: done as Waiting['done'], failed });
      this.#worker.postMessage({ ...order, id }, give);
    });
  }

  ask<Name extends keyof Questions>(
    name: Name,
    ask: Questions[Name]['ask'],
  ): Promise<Questions[Name]['answer']> {
    return this.#order({ kind: 'ask', name, ask });
  }

  /** The picture belongs to the engine after this. */
  look(picture: ImageBitmap | VideoFrame, time: number, view: View): Promise<Looked> {
    return this.#order({ kind: 'look', picture, time, view }, [picture]);
  }

  /** Also this picture belongs to the engine afterwards. */
  mark(picture: ImageBitmap): Promise<null> {
    return this.#order({ kind: 'mark', picture }, [picture]);
  }

  shot(i: number, view: View): Promise<Looked> {
    return this.#order({ kind: 'shot', i, view });
  }

  stop() {
    this.#worker.terminate();
    for (const waiting of this.#waiting.values()) waiting.failed(new Error('Stopped.'));
    this.#waiting.clear();
  }
}
