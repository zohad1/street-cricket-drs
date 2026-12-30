/**
 * Films one ball of the made-up street, for the sample on the website and for the tests.
 * It needs ffmpeg: node tools/sample.ts <seed>
 */
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { readFileSync, writeFileSync } from 'node:fs';

const [WIDE, HIGH, RATE] = [1280, 720, 30];
const seed = Number(process.argv[2] ?? 1);
const site = new URL('../apps/web/', import.meta.url);

const { instance } = await WebAssembly.instantiate(
  readFileSync(new URL('src/lib/engine.wasm', site)),
);
const engine = instance.exports as unknown as {
  memory: WebAssembly.Memory;
  room(length: number): number;
  give_back(at: number, length: number): void;
  answer(at: number, length: number): number;
  shot(i: number): number;
};

function take(at: number): Uint8Array {
  const length = new DataView(engine.memory.buffer).getUint32(at, true);
  const bytes = new Uint8Array(engine.memory.buffer).slice(at + 4, at + 5 + length);
  engine.give_back(at, length + 5);
  if (bytes[0]) throw new Error(new TextDecoder().decode(bytes.subarray(1)));
  return bytes.subarray(1);
}

const question = new TextEncoder().encode(
  JSON.stringify({ name: 'bowl', ask: { seed, look: { wide: WIDE, high: HIGH, rate: RATE } } }),
);
const at = engine.room(question.length);
new Uint8Array(engine.memory.buffer, at, question.length).set(question);
const film = JSON.parse(new TextDecoder().decode(take(engine.answer(at, question.length))));

const input = `-f rawvideo -pix_fmt rgba -s ${WIDE}x${HIGH} -r ${RATE} -i -`;
const output = '-c:v libvpx-vp9 -crf 34 -b:v 0 -g 15 -row-mt 1 -pix_fmt yuv420p -an -y sample.webm';
const ffmpeg = spawn('ffmpeg', `-v error ${input} ${output}`.split(' '), {
  cwd: new URL('public/', site),
  stdio: ['pipe', 'inherit', 'inherit'],
});
const done = once(ffmpeg, 'close');
const start = Math.max(0, Math.floor((film.release - 1.2) * RATE));
for (let i = start; i < film.count; i++) {
  if (!ffmpeg.stdin.write(take(engine.shot(i)).subarray(8))) await once(ffmpeg.stdin, 'drain');
}
ffmpeg.stdin.end();
await done;

const inPicture = (marks: number[][]) =>
  marks.map(([x = 0, y = 0]) => [+(x / WIDE).toFixed(4), +(y / HIGH).toFixed(4)]);
const { length, bowler, batter, bowlerMarks, batterMarks } = film.street;
const sample = {
  release: +(film.release - start / RATE).toFixed(2),
  length: +length.toFixed(1),
  bowler,
  batter,
  marks: { bowler: inPicture(bowlerMarks), batter: inPicture(batterMarks) },
  leftHanded: film.leftHanded,
  truth: film.truth,
};
writeFileSync(
  new URL('src/features/match/sample.json', site),
  `${JSON.stringify(sample, null, 2)}\n`,
);
console.log(sample);
