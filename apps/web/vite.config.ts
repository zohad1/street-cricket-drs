import react from '@vitejs/plugin-react';
import { defineConfig } from 'vite';

/** Also in vercel.json. Everything works in the page, so there is no other address in it. */
const headers = {
  'Content-Security-Policy':
    "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self' blob: data:; media-src 'self' blob: mediastream:; worker-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'",
  'Permissions-Policy': 'camera=(self), microphone=(), geolocation=()',
  'X-Content-Type-Options': 'nosniff',
  'Referrer-Policy': 'no-referrer',
};

export default defineConfig({
  plugins: [react()],
  // Inlined fonts would need a weaker security policy.
  build: { assetsInlineLimit: 0 },
  worker: { format: 'es' },
  preview: { headers },
});
