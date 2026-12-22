// The About window: which version this is, and whether there is a newer one.

import { $ } from './dom.js';

const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

/** The version to update to, once we know of one. */
let latest = null;

function say(text, kind) {
  $('status').textContent = text;
  $('status').className = `about__status${kind ? ` about__status--${kind}` : ''}`;
}

/** Do something with both buttons off, and say why when it fails. */
async function attempt(work) {
  $('btn-check').disabled = true;
  $('btn-download').disabled = true;
  try {
    await work();
  } catch (error) {
    say(String(error), 'error');
  } finally {
    $('btn-check').disabled = false;
    $('btn-download').disabled = false;
  }
}

const check = () => attempt(async () => {
  say('Checking…');
  latest = await invoke('check_for_updates');
  $('btn-download').hidden = !latest;
  $('btn-download').textContent = `Download v${latest}`;
  if (latest) say(`Update available: v${latest}`, 'success');
  else say("You're up to date.");
});

const download = () => attempt(async () => {
  say('Downloading update…');
  await invoke('download_and_install');
  // The app restarts by itself.
});

/** Update if "Update available" was clicked in the tray menu. The app tells once. */
async function updateIfAsked() {
  if (!(await invoke('take_pending_download'))) return;
  if (!latest) await check();
  if (latest) await download();
}

$('btn-check').addEventListener('click', check);
$('btn-download').addEventListener('click', download);

listen('trigger-download', updateIfAsked);

const versions = await invoke('get_versions');
$('app-version').textContent = versions.app;
$('core-version').textContent = versions.core;
// The tray opens this window and asks before it is ready to hear.
await updateIfAsked();
