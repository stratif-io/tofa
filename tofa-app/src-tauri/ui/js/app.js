// The popover. Secrets stay in the app: all this page holds is names and codes,
// and it starts afresh when the vault locks so as to forget even those.

import { $, drawing, el } from './dom.js';
import { iconForIssuer } from './issuer-icons.js';

const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

/** The accounts in the vault and their current codes, once it is open. */
let entries = [];
let isOpen = false;
/** The account whose details are shown. */
let selected = null;
/** The QR codes on show, and the one on screen. */
let qrs = [];
let qrIndex = 0;
/** The settings as they were last saved. */
let settings;
/** Where the back button of these two views leads. */
let qrsFrom;
let settingsFrom;

// ── Views ──────────────────────────────────────────────────────────────────

const currentView = () => document.querySelector('.view.active').id;

/** What Escape and the back button do in each view. */
const back = {
  'view-list': () => {
    $('search-input').value = '';
    renderList();
  },
  'view-detail': goToList,
  'view-add': goToList,
  'view-export': goToList,
  'view-qr': () => {
    $('qr-image').removeAttribute('src');
    showView(qrsFrom);
  },
  'view-settings': () => {
    applyTheme(settings.theme);
    showView(settingsFrom);
  },
};

function showView(id) {
  $(currentView()).classList.remove('active');
  $(id).classList.add('active');
  $(id).querySelector('[data-focus]').focus();
}

/** Back to the accounts, leaving no secret behind in the other views. */
function goToList() {
  selected = null;
  clearTimeout(hideTimer);
  delete $('view-detail').dataset.account;
  $('detail-meta-body').replaceChildren();
  $('qr-image').removeAttribute('src');
  showView('view-list');
}

for (const button of document.querySelectorAll('.btn-back')) {
  button.addEventListener('click', () => back[currentView()]());
}
for (const button of document.querySelectorAll('.btn-close')) {
  button.addEventListener('click', () => button.closest('dialog').close());
}

// ── Messages ───────────────────────────────────────────────────────────────

let toastTimer;

/** Say something for a moment, or until it is clicked. */
function toast(message, { error = false, stay = false } = {}) {
  clearTimeout(toastTimer);
  $('toast').textContent = message;
  $('toast').className = `toast visible${error ? ' error' : ''}${stay ? ' stay' : ''}`;
  if (!stay) toastTimer = setTimeout(hideToast, error ? 6000 : 2500);
}

function hideToast() {
  $('toast').className = 'toast';
}

$('toast').addEventListener('click', hideToast);

/** Do something, and say why when it fails. */
async function attempt(work) {
  try {
    return await work();
  } catch (error) {
    toast(String(error), { error: true });
    return undefined;
  }
}

/** Do something that takes a while. `cancel` is for what the user can give up. */
async function wait(message, work, cancel) {
  const giveUp = $('btn-busy-cancel');
  let cancelled = false;
  giveUp.hidden = !cancel;
  giveUp.onclick = () => {
    cancelled = true;
    $('busy').classList.remove('visible');
    cancel();
  };
  $('busy-message').textContent = message;
  $('busy').classList.add('visible');
  try {
    return await work();
  } catch (error) {
    if (!cancelled) throw error;
    return undefined;
  } finally {
    $('busy').classList.remove('visible');
  }
}

// ── Locked ─────────────────────────────────────────────────────────────────

/** Whether the passphrase is for a vault to create. */
let isNewVault = false;

async function start() {
  settings = await invoke('get_settings');
  applyTheme(settings.theme);
  isNewVault = !(await invoke('vault_exists'));
  $('confirm-wrap').hidden = !isNewVault;
  $('btn-unlock-submit').textContent = isNewVault ? 'Create vault' : 'Unlock';
  $('unlock-error').textContent = sessionStorage.getItem('locked-because') ?? '';
  sessionStorage.removeItem('locked-because');
  $('input-passphrase').focus();
}

/** Sir Wink opens his eye on the vault, or closes it again. */
function wink(open) {
  for (const logo of $('view-locked').querySelectorAll('.logo-svg')) {
    logo.firstElementChild.setAttribute('href', open ? '#tofa-open' : '#tofa-wink');
    logo.classList.toggle('eye-opening', open);
    logo.classList.toggle('eye-closing', !open);
  }
}

$('form-unlock').addEventListener('submit', async (event) => {
  event.preventDefault();
  const passphrase = $('input-passphrase').value;
  const confirmed = !isNewVault || passphrase === $('input-passphrase-confirm').value;
  $('unlock-error').textContent = confirmed ? '' : 'Passphrases do not match.';
  if (!confirmed) return;
  wink(true);
  try {
    entries = isNewVault
      ? await wait('Creating vault…', () => invoke('create_vault', { passphrase }))
      : await wait('Decrypting vault…', () => invoke('unlock', { passphrase }));
    isOpen = true;
    renderList();
    goToList();
    tick();
  } catch (error) {
    wink(false);
    $('unlock-error').textContent = String(error);
    $('input-passphrase').focus();
  } finally {
    $('input-passphrase').value = '';
    $('input-passphrase-confirm').value = '';
  }
});

// Nothing of the vault may stay on screen, in the page, or in an answer that is
// still on its way.
listen('session-locked', ({ payload }) => {
  if (payload) sessionStorage.setItem('locked-because', payload);
  location.reload();
});

$('btn-lock').addEventListener('click', () => invoke('lock'));

// The vault locks when nobody uses the app, which only the page can tell.
let lastSeen = 0;
for (const sign of ['pointerdown', 'keydown', 'wheel']) {
  document.addEventListener(sign, () => {
    if (Date.now() - lastSeen < 5000) return;
    lastSeen = Date.now();
    invoke('stay_unlocked');
  }, { capture: true, passive: true });
}

// ── Codes ──────────────────────────────────────────────────────────────────

const urgency = (seconds) => (seconds < 5 ? 'danger' : seconds < 10 ? 'warning' : 'brand');

function paint(box, seconds, period) {
  box.style.setProperty('--urgency', `var(--${urgency(seconds)})`);
  box.style.setProperty('--progress', `${(100 * seconds) / Math.max(period, 1)}%`);
}

/** Show the code of each account on screen, and how long it has left. */
function showCodes() {
  const now = Math.floor(Date.now() / 1000);
  paint($('global-progress'), 30 - (now % 30), 30);
  for (const box of document.querySelectorAll('[data-account]')) {
    const entry = entries.find((other) => other.id === box.dataset.account);
    const seconds = Math.max(0, entry.valid_until - now);
    box.querySelector('.code').textContent = entry.code;
    box.querySelector('.timer').textContent = `${seconds}s`;
    paint(box, seconds, entry.period);
  }
}

let tickTimer;

/** Every second, or when WebKit agrees to in a page that nobody looks at. */
async function tick() {
  clearTimeout(tickTimer);
  tickTimer = setTimeout(tick, 1000 - (Date.now() % 1000));
  if (entries.some((entry) => entry.valid_until <= Date.now() / 1000)) {
    await attempt(refresh);
  }
  showCodes();
}

/** The popover shows again: its clock may be late, and the vault may have changed. */
async function wake() {
  if (!isOpen) return;
  await attempt(refresh);
  tick();
}

document.addEventListener('visibilitychange', wake);
window.addEventListener('focus', wake);

/** Get the accounts again: new codes, and what another tofa changed. */
async function refresh() {
  const names = () => JSON.stringify(entries.map((entry) => [entry.id, entry.name]));
  const before = names();
  entries = await invoke('get_entries');
  if (names() === before) return;
  if (selected && !entries.some((entry) => entry.id === selected.id)) goToList();
  renderList();
}

const copyCode = (id) => attempt(async () => {
  await invoke('copy_code', { id });
  toast('Copied!');
});

// ── List ───────────────────────────────────────────────────────────────────

function iconFor(entry) {
  const issuer = entry.issuer || entry.account;
  const icon = iconForIssuer(issuer);
  if (!icon) return el('span', { class: 'account-icon', 'aria-hidden': 'true' }, issuer.charAt(0).toUpperCase());
  const svg = drawing(icon.id, 'account-icon-svg');
  svg.style.color = icon.color;
  return svg;
}

const titleOf = (entry) => entry.issuer || entry.name;
const loginOf = (entry) => (entry.issuer ? entry.account : '');

function row(entry) {
  const open = ({ metaKey }) => (metaKey ? copyCode(entry.id) : openDetail(entry));
  return el('div', { class: 'account-item', 'data-account': entry.id },
    el('button', { class: 'account-open', type: 'button', title: '⌘-click to copy the code', onclick: open },
      iconFor(entry),
      el('span', { class: 'account-names' },
        el('span', { class: 'account-name' }, titleOf(entry)),
        el('span', { class: 'account-login' }, loginOf(entry)))),
    el('button', { class: 'account-copy', type: 'button', title: 'Copy code', onclick: () => copyCode(entry.id) },
      el('span', { class: 'sr-only' }, `Copy the code of ${entry.name}: `),
      el('span', { class: 'code' }),
      el('span', { class: 'timer' })));
}

function emptyList(searched) {
  if (searched) {
    return el('div', { class: 'empty-state' },
      el('p', { class: 'empty-state-title' }, 'No results'),
      el('p', { class: 'empty-state-sub' }, `No accounts match "${searched}"`));
  }
  return el('div', { class: 'empty-state' },
    el('p', { class: 'empty-state-title' }, 'No accounts yet'),
    el('p', { class: 'empty-state-sub' }, 'Add your first TOTP account to get started'),
    el('button', { class: 'btn btn-primary empty-state-btn', type: 'button', onclick: openAdd }, 'Add account'));
}

/** Show the accounts that match the search. */
function renderList() {
  const searched = $('search-input').value.trim();
  const matching = entries.filter((entry) => entry.name.toLowerCase().includes(searched.toLowerCase()));
  $('account-list').replaceChildren(...(matching.length ? matching.map(row) : [emptyList(searched)]));
  showCodes();
}

$('search-input').addEventListener('input', renderList);

// ── Details ────────────────────────────────────────────────────────────────

function openDetail(entry) {
  selected = entry;
  $('detail-title').textContent = titleOf(entry);
  $('detail-icon').replaceChildren(iconFor(entry));
  $('view-detail').dataset.account = entry.id;
  showMeta(null);
  showCodes();
  showView('view-detail');
}

let hideTimer;

/** Show what the account is made of, with its secret once it is `revealed`. */
function showMeta(revealed) {
  clearTimeout(hideTimer);
  if (revealed) hideTimer = setTimeout(() => showMeta(null), 30000);
  const hidden = () => el('button', {
    class: 'secret-masked',
    type: 'button',
    title: 'Click to reveal',
    onclick: () => $('dialog-reveal').showModal(),
  }, '●'.repeat(16));
  const uri = revealed ? revealed.uri : hidden();
  const rows = [
    ['ID', selected.id],
    ['Issuer', selected.issuer || '—'],
    ['Account', selected.account || '—'],
    ['Algorithm', selected.algorithm],
    ['Digits', selected.digits],
    ['Period', `${selected.period}s`],
    ['Added', selected.created_at || '—'],
    ['Secret', revealed ? revealed.secret : hidden()],
    ['URI', uri],
  ];
  $('detail-meta-body').replaceChildren(
    ...rows.map(([label, value]) => el('tr', {}, el('td', {}, label), el('td', {}, value))),
  );
  if (revealed) return;
  attempt(async () => {
    uri.textContent = await invoke('get_masked_uri', { id: selected.id });
  });
}

$('dialog-reveal').addEventListener('close', () => {
  $('reveal-passphrase').value = '';
  $('reveal-error').textContent = '';
});

$('form-reveal').addEventListener('submit', async (event) => {
  event.preventDefault();
  const passphrase = $('reveal-passphrase').value;
  try {
    const revealed = await invoke('reveal', { id: selected.id, passphrase });
    $('dialog-reveal').close();
    showMeta(revealed);
  } catch (error) {
    $('reveal-error').textContent = String(error);
  }
});

$('btn-detail-copy').addEventListener('click', () => copyCode(selected.id));

$('btn-detail-copy-uri').addEventListener('click', () => attempt(async () => {
  await invoke('copy_uri', { id: selected.id });
  toast('URI copied to clipboard');
}));

$('btn-detail-qr').addEventListener('click', () => attempt(async () => {
  const image = await invoke('generate_entry_qr', { id: selected.id });
  showQrs([{ name: selected.name, data_uri: image }]);
}));

$('btn-detail-delete').addEventListener('click', () => {
  $('delete-name').textContent = selected.name;
  $('dialog-delete').showModal();
});

$('btn-delete-confirm').addEventListener('click', () => attempt(async () => {
  $('dialog-delete').close();
  await wait('Deleting…', () => invoke('delete_entry', { id: selected.id }));
  await refresh();
  toast('Deleted');
}));

// ── QR codes ───────────────────────────────────────────────────────────────

function showQrs(items) {
  qrs = items;
  qrsFrom = currentView();
  $('qr-pager').hidden = items.length === 1;
  $('btn-qr-save').textContent = items.length === 1 ? 'Save PNG' : 'Save all';
  showQr(0);
  showView('view-qr');
}

function showQr(index) {
  qrIndex = Math.max(0, Math.min(index, qrs.length - 1));
  $('qr-title').textContent = qrs[qrIndex].name;
  $('qr-image').src = qrs[qrIndex].data_uri;
  $('qr-counter').textContent = `${qrIndex + 1} of ${qrs.length}`;
}

$('btn-qr-previous').addEventListener('click', () => showQr(qrIndex - 1));
$('btn-qr-next').addEventListener('click', () => showQr(qrIndex + 1));

$('btn-qr-save').addEventListener('click', () => attempt(async () => {
  const saved = qrs.length === 1
    ? await invoke('save_qr_png', { name: qrs[0].name, dataUri: qrs[0].data_uri })
    : await invoke('save_qr_zip', { items: qrs });
  if (saved) toast('Saved');
}));

// ── Export ─────────────────────────────────────────────────────────────────

/** The single QR code has no room for how long the codes of an account last. */
function unusualPeriod({ period }) {
  if (period === 30) return '';
  const title = `Codes last ${period}s, which the single QR cannot tell: use the list of QRs`;
  return el('span', { class: 'export-badge', title }, `${period}s`);
}

$('btn-export').addEventListener('click', () => {
  $('export-list').replaceChildren(...entries.map((entry) => el('label', { class: 'export-item' },
    el('input', { type: 'checkbox', value: entry.id, checked: '' }),
    el('span', { class: 'account-name' }, titleOf(entry)),
    unusualPeriod(entry),
    el('span', { class: 'account-login' }, loginOf(entry)))));
  showView('view-export');
});

/** Do something with the ids of the accounts that are ticked. */
const withTicked = (work) => () => attempt(async () => {
  const ticked = [...$('export-list').querySelectorAll(':checked')].map((box) => box.value);
  if (ticked.length) await work(ticked);
  else toast('Select at least one account', { error: true });
});

const accounts = (ids) => `${ids.length} account${ids.length > 1 ? 's' : ''}`;

$('btn-export-one').addEventListener('click', withTicked(async (ids) => {
  showQrs([{ name: accounts(ids), data_uri: await invoke('generate_selection_qr', { ids }) }]);
}));

$('btn-export-each').addEventListener('click', withTicked(async (ids) => {
  showQrs(await invoke('generate_otpauth_list', { ids }));
}));

$('btn-export-uris').addEventListener('click', withTicked(async (ids) => {
  if (!(await invoke('save_uri_list', { ids }))) return;
  goToList();
  toast(`Saved ${accounts(ids)}`);
}));

// ── Adding accounts ────────────────────────────────────────────────────────

function openAdd() {
  $('form-add').reset();
  $('add-error').textContent = '';
  showView('view-add');
}

$('btn-add').addEventListener('click', openAdd);

/** Go back to the list with the accounts that `read` added to the vault. */
async function add(message, read, cancel) {
  const outcome = await wait(message, read, cancel);
  if (!outcome) return;
  await refresh();
  goToList();
  toast(outcome.message, { stay: !outcome.complete });
}

$('form-add').addEventListener('submit', async (event) => {
  event.preventDefault();
  const text = $('input-uri').value.trim();
  $('add-error').textContent = text ? '' : 'Enter an otpauth:// URI.';
  if (!text) return;
  try {
    await add('Saving…', () => invoke('add_from_text', { text }));
  } catch (error) {
    $('add-error').textContent = String(error);
  }
});

$('btn-open-file').addEventListener('click', () => attempt(
  () => add('Importing files…', () => invoke('pick_and_import_files')),
));

const scanCamera = () => attempt(() => add(
  'Scan the QR code in your browser…',
  () => invoke('scan_camera'),
  () => invoke('cancel_scan'),
));

$('btn-scan-camera').addEventListener('click', scanCamera);

$('btn-scan-screen').addEventListener('click', () => attempt(async () => {
  for (const seconds of [3, 2, 1]) {
    toast(`Scanning in ${seconds}…`);
    await new Promise((resolve) => { setTimeout(resolve, 1000); });
  }
  await add('Scanning screen for QR codes…', () => invoke('scan_screen'));
}));

listen('scan-step', ({ payload }) => { $('busy-message').textContent = payload; });

// ── Settings ───────────────────────────────────────────────────────────────

const settingsForm = $('form-settings').elements;

const openSettings = () => attempt(async () => {
  if (currentView() === 'view-settings') return;
  settings = await invoke('get_settings');
  settingsFrom = currentView();
  settingsForm.vault_path.value = settings.vault_path;
  settingsForm.theme.value = settings.theme;
  settingsForm.lock_after.value = settings.lock_after_seconds ?? 'never';
  settingsForm.check_for_updates.checked = settings.check_for_updates;
  $('settings-error').textContent = '';
  showView('view-settings');
});

for (const button of document.querySelectorAll('.btn-settings')) {
  button.addEventListener('click', openSettings);
}

for (const choice of settingsForm.theme) {
  choice.addEventListener('change', () => applyTheme(choice.value));
}

$('btn-browse-vault').addEventListener('click', () => attempt(async () => {
  const picked = await invoke('pick_vault_folder');
  if (picked) settingsForm.vault_path.value = picked;
}));

/** `never`, a number of seconds, or nothing when it is none of the choices. */
function chosenDelay() {
  const chosen = settingsForm.lock_after.value;
  if (chosen === '') return settings.lock_after_seconds;
  return chosen === 'never' ? null : Number(chosen);
}

$('form-settings').addEventListener('submit', async (event) => {
  event.preventDefault();
  try {
    await invoke('save_settings', {
      settings: {
        vault_path: settingsForm.vault_path.value,
        theme: settingsForm.theme.value,
        lock_after_seconds: chosenDelay(),
        check_for_updates: settingsForm.check_for_updates.checked,
      },
    });
    showView(settingsFrom);
    toast('Settings saved');
    if (!isOpen) await start();
  } catch (error) {
    $('settings-error').textContent = String(error);
  }
});

// ── Tray and keyboard ──────────────────────────────────────────────────────

listen('tray-action', ({ payload }) => {
  if (payload === 'settings') openSettings();
  if (payload === 'scan-camera' && isOpen) scanCamera();
});

document.addEventListener('keydown', (event) => {
  if (document.querySelector('dialog[open]')) return;
  if (event.key === 'Escape') back[currentView()]?.();
  if (!isOpen || !(event.metaKey || event.ctrlKey)) return;
  if (event.key === 'n') openAdd();
  else if (event.key === 'k') goToList();
  else return;
  event.preventDefault();
});

start();
