import { copyFileSync } from 'node:fs';

/** The host of the website has no Rust, so the built engine is kept in the repository. */
copyFileSync(
  new URL('../../target/wasm32-unknown-unknown/web/web.wasm', import.meta.url),
  new URL('./src/lib/engine.wasm', import.meta.url),
);
