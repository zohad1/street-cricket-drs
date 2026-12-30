import { openCamera } from './video.ts';

/** Where the pictures come from. */
export type Source =
  { kind: 'camera'; stream: MediaStream } | { kind: 'film'; film: string; sample?: boolean };

export async function fromCamera(): Promise<Source> {
  return { kind: 'camera', stream: await openCamera() };
}

export function fromFilm(file: File): Source {
  return { kind: 'film', film: URL.createObjectURL(file) };
}

export function close(source: Source) {
  if (source.kind === 'film') URL.revokeObjectURL(source.film);
  else for (const track of source.stream.getTracks()) track.stop();
}

/** A film of the made-up street, for everybody who has no street at hand. */
export function sampleFilm(): Source {
  return { kind: 'film', film: '/sample.webm', sample: true };
}

export interface Still {
  picture: ImageBitmap;
  /** Where in the film it is, and how long the film is. */
  time: number;
  long: number;
}

/** One picture of the street, in full size, to mark the wickets in. */
export async function stillOf(source: Source, time = 0): Promise<Still> {
  const video = document.createElement('video');
  video.muted = true;
  video.playsInline = true;
  video.preload = 'auto';
  const when = (name: 'loadeddata' | 'seeked') =>
    new Promise((done, failed) => {
      video.addEventListener(name, done, { once: true });
      video.addEventListener('error', () => failed(new Error('No picture.')), { once: true });
    });
  const ready = when('loadeddata');
  if (source.kind === 'camera') video.srcObject = source.stream;
  else video.src = source.film;
  try {
    // Some browsers load no picture before a film plays. Others stop hidden films to save power.
    video.play().catch(() => undefined);
    await ready;
    if (source.kind === 'film') {
      video.pause();
      const there = when('seeked');
      video.currentTime = time;
      await there;
    }
    const long = Number.isFinite(video.duration) ? video.duration : 0;
    return { picture: await createImageBitmap(video), time, long };
  } finally {
    video.pause();
    video.srcObject = null;
    video.removeAttribute('src');
  }
}
