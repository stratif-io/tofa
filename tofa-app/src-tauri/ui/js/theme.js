// Loaded in the head: the page must not flash in the wrong colours first.
'use strict';

const systemIsLight = window.matchMedia('(prefers-color-scheme: light)');

/** Use this theme from now on: `system`, `dark` or `light`. */
function applyTheme(theme) {
  localStorage.setItem('theme', theme);
  const light = theme === 'light' || (theme !== 'dark' && systemIsLight.matches);
  document.documentElement.dataset.theme = light ? 'light' : 'dark';
}

const lastTheme = () => localStorage.getItem('theme') ?? 'system';
systemIsLight.addEventListener('change', () => applyTheme(lastTheme()));
applyTheme(lastTheme());
