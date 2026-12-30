import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import './base.css';
import { Site } from './Site.tsx';

const root = document.getElementById('root');
if (root) {
  createRoot(root).render(
    <StrictMode>
      <Site />
    </StrictMode>,
  );
}
