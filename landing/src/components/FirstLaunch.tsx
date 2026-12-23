import { useRef } from 'react';
import CopyButton from './CopyButton';

const UNBLOCK = 'xattr -dr com.apple.quarantine /Applications/Tofa.app';

/** Why macOS stops the app the first time, and how to let it through. */
export default function FirstLaunch() {
  const dialog = useRef<HTMLDialogElement>(null);
  const close = () => dialog.current?.close();

  return (
    <>
      <button type="button" onClick={() => dialog.current?.showModal()} data-umami-event="install-dmg-notarized-info" className="link py-2 font-bold">
        Help with the first launch
      </button>
      <dialog
        ref={dialog}
        aria-labelledby="first-launch"
        onClick={(event) => event.target === dialog.current && close()} // Outside of what it holds.
        className="m-auto w-[calc(100%-2rem)] max-w-[38rem] bg-paper text-ink backdrop:bg-ink/75"
      >
        <div className="p-6 md:p-9">
          <h2 id="first-launch" className="text-heading">First launch on macOS</h2>
          <p className="mt-3">Apple has not notarized TOFA yet, so macOS stops it the first time you open it. One command settles it:</p>
          <pre className="mt-4 bg-ink p-4 text-[0.9375rem] whitespace-pre-wrap text-paper"><code>{UNBLOCK}</code></pre>
          <div className="mt-3"><CopyButton value={UNBLOCK} umamiEvent="install-copy-quarantine" /></div>
          <p className="mt-6">Or without the terminal:</p>
          <ol className="mt-2 list-decimal space-y-1 pl-6">
            <li>Open TOFA, and dismiss the warning.</li>
            <li>In System Settings, open Privacy &amp; Security and scroll down to Security.</li>
            <li>Click Open Anyway next to TOFA, and confirm.</li>
          </ol>
          <div className="mt-7 flex flex-wrap items-center justify-between gap-4">
            <a className="link font-bold" href="https://docs.tofa.stratif.io/security.html#unsigned-build" data-umami-event="link-install-unsigned-build">Why it is not notarized</a>
            <button type="button" onClick={close} className="button [--behind:var(--color-paper)]"><span>Close</span></button>
          </div>
        </div>
      </dialog>
    </>
  );
}
