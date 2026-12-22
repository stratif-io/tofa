import CopyButton from './CopyButton';
import { Tabs, TabsContent, TabsList, TabsTrigger } from './ui/tabs';

const TABS = [
  { id: 'shell', label: 'Shell', lines: ['curl -fsSL https://tofa.stratif.io/install.sh | sh'], note: 'For macOS and Linux. It puts one file on your machine, and needs nothing else.' },
  { id: 'macos', label: 'Homebrew', lines: ['brew install stratif-io/tofa/tofa'], note: 'For macOS and Linux. Homebrew asks you to trust it first: TOFA has its own tap. On a Mac, add --cask to get the menu bar app.' },
  { id: 'cargo', label: 'Cargo', lines: ['cargo install tofa'], note: 'It compiles on your machine, from crates.io. With cargo binstall tofa, there is nothing to compile.' },
  { id: 'source', label: 'Source', lines: ['git clone https://github.com/stratif-io/tofa', 'cd tofa', 'cargo build --release'], note: 'Then run ./target/release/tofa.' },
];

export default function Install() {
  return (
    <Tabs defaultValue="shell">
      <TabsList aria-label="Ways to install the command">
        {TABS.map(({ id, label }) => <TabsTrigger key={id} value={id} data-umami-event={`install-tab-${id}`}>{label}</TabsTrigger>)}
      </TabsList>
      {TABS.map(({ id, lines, note }) => (
        <TabsContent key={id} value={id}>
          <div className="mt-4 flex min-h-[8.5rem] items-center justify-between gap-x-8 gap-y-5 bg-ink p-6 text-paper max-md:flex-col max-md:items-stretch max-sm:px-4 md:px-8">
            <pre className="min-w-0 overflow-x-auto text-[clamp(1rem,2.3vw,2.125rem)] leading-normal font-bold tracking-[-0.02em] max-md:wrap-anywhere max-md:whitespace-pre-wrap max-sm:text-[min(1rem,3.9vw)]"><code>{lines.join('\n')}</code></pre>
            <CopyButton value={lines.join('\n')} umamiEvent={`install-copy-${id}`} />
          </div>
          <p className="mt-4 max-w-[34em]">{note}</p>
        </TabsContent>
      ))}
    </Tabs>
  );
}
