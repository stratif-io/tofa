import { describe, expect, it } from 'vitest';
import { EXAMPLE } from '../src/lib/clock';
import { answer, watched } from '../src/lib/shell';

const texts = (input: string) => answer(input, EXAMPLE).lines.map(({ text }) => text);

describe('the shell of the page answers as the real one does', () => {
  it.each([
    ['tofa code github', ['Passphrase:', '856 429']],
    ['tofa code gith', ['Passphrase:', '856 429']],
    ['  tofa   code github --raw ', ['Passphrase:', '856429']],
    ['tofa code --copy github', ['Passphrase:', '856 429', 'Copied · github']],
    ['tofa code nope', ['Passphrase:', 'Error: no account matching "nope".']],
    ['ls', ['This shell only knows tofa.']],
    ['', []],
  ])('%s', (input, lines) => {
    expect(texts(input)).toEqual(lines);
  });

  it('refuses a name that several accounts match', () => {
    expect(texts('tofa code git')).toEqual([
      'Passphrase:',
      'Error: "git" matches multiple accounts:',
      '  GitHub:sirwink (id: GitHub:sirwink@1797971761)',
      '  GitLab:sirwink (id: GitLab:sirwink@1797971762)',
      'Use the full id to disambiguate.',
    ]);
  });

  it('takes the full id', () => {
    expect(texts('tofa code GitHub:sirwink@1797971761')).toEqual(['Passphrase:', '856 429']);
  });

  it('gives what goes to the clipboard', () => {
    expect(answer('tofa code github --copy', EXAMPLE).copy).toBe('856429');
    expect(answer('tofa code github', EXAMPLE).copy).toBeUndefined();
  });

  it('keeps watching a code', () => {
    const { watch } = answer('tofa code github --watch', EXAMPLE);
    expect(watched(watch!, EXAMPLE)).toBe('GitHub:sirwink   856 429   ████████████░░░░░░░░   18s');
    expect(watched(watch!, { ...EXAMPLE, left: 1 })).toBe('GitHub:sirwink   856 429   ░░░░░░░░░░░░░░░░░░░░   1s');
  });

  it('draws the table of the accounts', () => {
    const table = texts('tofa list --codes');
    expect(table[1]).toBe('┌───────────────────────────────────────┬────────────────────────────┬─────────┬─────────┐');
    expect(table[2]).toBe('│ id                                    │ name                       │ code    │ expires │');
    expect(table[4]).toBe('│ GitHub:sirwink@1797971761             │ GitHub:sirwink             │ 856 429 │ 18s     │');
    expect(table).toHaveLength(13);
  });

  it('says which commands only the real one has', () => {
    expect(texts('tofa import aegis.json')).toEqual(['This page only knows code and list. Install TOFA for import.']);
    expect(texts('tofa')).toEqual(['That opens the full-screen terminal: here it is, just below.']);
  });

  it('empties the screen', () => {
    expect(answer('clear', EXAMPLE).clear).toBe(true);
  });
});
