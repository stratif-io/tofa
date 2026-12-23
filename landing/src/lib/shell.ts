import { PERIOD, type Moment } from './clock';
import { ACCOUNTS, type Account } from './demo';
import { spaced, totp } from './totp';

export interface Line { text: string; tone?: 'code' | 'good' | 'bad' | 'muted' }
export interface Answer {
  lines: Line[];
  copy?: string; // What goes to the clipboard.
  watch?: Account; // The account whose code stays on screen, up to date.
  clear?: boolean;
}

const fullName = ({ issuer, name }: Account) => `${issuer}:${name}`;
const id = (account: Account) => `${fullName(account)}@${account.added}`;

/** What `tofa` answers to a command, with the demo vault. The texts are those of the real one. */
export function answer(input: string, { step, left }: Moment): Answer {
  const [tool, command, ...rest] = input.trim().split(/\s+/);
  if (!tool) return { lines: [] };
  if (tool === 'clear') return { lines: [], clear: true };
  if (tool !== 'tofa') return { lines: [{ text: 'This shell only knows tofa.', tone: 'muted' }] };
  if (!command) return { lines: [{ text: 'That opens the full-screen terminal: here it is, just below.', tone: 'muted' }] };

  const asked: Line = { text: 'Passphrase:', tone: 'muted' };
  const code = (account: Account) => totp(account.secret, step);
  if (command === 'list') {
    const columns = [
      ['id', ...ACCOUNTS.map(id)],
      ['name', ...ACCOUNTS.map(fullName)],
      ...(rest.includes('--codes') ? [['code', ...ACCOUNTS.map((account) => spaced(code(account)))], ['expires', ...ACCOUNTS.map(() => `${left}s`)]] : []),
    ];
    return { lines: [asked, ...table(columns).map((text) => ({ text }))] };
  }
  if (command !== 'code') {
    return { lines: [{ text: `This page only knows code and list. Install TOFA for ${command.replace(/^-+/, '')}.`, tone: 'muted' }] };
  }

  const name = rest.find((word) => !word.startsWith('--'));
  if (!name) return { lines: [{ text: 'error: the following required arguments were not provided: <NAME>', tone: 'bad' }] };
  const wanted = name.toLowerCase();
  const found = ACCOUNTS.filter((account) => id(account).toLowerCase().includes(wanted));
  if (found.length > 1) {
    const each = found.map((account) => ({ text: `  ${fullName(account)} (id: ${id(account)})` }));
    return { lines: [asked, { text: `Error: "${name}" matches multiple accounts:`, tone: 'bad' }, ...each, { text: 'Use the full id to disambiguate.' }] };
  }
  const [account] = found;
  if (!account) return { lines: [asked, { text: `Error: no account matching "${name}".`, tone: 'bad' }] };
  if (rest.includes('--watch')) return { lines: [asked], watch: account };
  const shown: Line = { text: rest.includes('--raw') ? code(account) : spaced(code(account)), tone: 'code' };
  return rest.includes('--copy')
    ? { lines: [asked, shown, { text: `Copied · ${name}`, tone: 'good' }], copy: code(account) }
    : { lines: [asked, shown] };
}

/** The line that `tofa code --watch` keeps up to date. */
export function watched(account: Account, { step, left }: Moment): string {
  const cells = Math.floor((left * 20) / PERIOD);
  return `${fullName(account)}   ${spaced(totp(account.secret, step))}   ${'█'.repeat(cells).padEnd(20, '░')}   ${left}s`;
}

/** Columns, each with its title first, in a box. */
function table(columns: string[][]): string[] {
  const widths = columns.map((column) => Math.max(...column.map((cell) => cell.length)));
  const rule = ([start, between, end]: string) => start + widths.map((width) => '─'.repeat(width + 2)).join(between) + end;
  const rows = columns[0].map((_, i) => `│ ${columns.map((column, c) => column[i].padEnd(widths[c])).join(' │ ')} │`);
  return [rule('┌┬┐'), rows[0], rule('├┼┤'), ...rows.slice(1), rule('└┴┘')];
}
