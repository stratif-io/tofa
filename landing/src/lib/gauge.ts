import { digits } from './blocks';
import { everySecond, PERIOD, urgency, type Moment } from './clock';
import { copy } from './copy';
import { ACCOUNTS } from './demo';
import { spaced, totp } from './totp';

const [GITHUB] = ACCOUNTS;
const all = <T extends Element>(selector: string, inside: ParentNode = document) => [...inside.querySelectorAll<T>(selector)];

/** Brings to life what every page has: the colour of the moment, the codes, the fields that empty. */
export function startCountdown() {
  let shown: Moment | undefined;
  everySecond((moment) => {
    document.documentElement.dataset.urgency = urgency(moment.left);
    if (moment.step !== shown?.step) showCodes(moment.step, shown !== undefined);
    shown = moment;
  });

  // The browser starts the fields a little after the page has said where: put them back on the second.
  const align = () => {
    for (const animation of document.getAnimations()) {
      if (!(animation instanceof CSSAnimation) || !['empty', 'stay'].includes(animation.animationName)) continue;
      animation.effect?.updateTiming({ delay: 0 });
      animation.currentTime = Date.now() % (PERIOD * 1000);
    }
  };
  align();
  document.addEventListener('visibilitychange', () => document.hidden || align());
}

/** Brings the first screen of the site to life. */
export function startGauge(gauge: HTMLElement) {
  let shown: Moment | undefined;
  let copied: number | undefined; // The step whose code was copied.

  everySecond((moment) => {
    if (moment.step !== shown?.step) copied = undefined;
    shown = moment;
    tellTime();
  });

  function tellTime() {
    if (!shown) return;
    const seconds = `${shown.left} ${shown.left === 1 ? 'second' : 'seconds'}`;
    const line = copied === shown.step ? `Copied. You have ${seconds} to paste it.` : `A real code, for the next ${seconds}. Click it.`;
    for (const place of all('[data-time]', gauge)) place.textContent = line;
  }

  // What lies under the field cannot show that it is pointed at or focused: its double does.
  const [real, double] = all('.gauge-face', gauge).map((face) => all('a, button', face));
  real.forEach((element, i) => {
    for (const [event, state, on] of [
      ['pointerenter', 'is-hover', true], ['pointerleave', 'is-hover', false],
      ['focus', 'is-focus', true], ['blur', 'is-focus', false],
    ] as const) {
      element.addEventListener(event, () => double[i].classList.toggle(state, on && (state === 'is-hover' || element.matches(':focus-visible'))));
    }
  });

  gauge.querySelector('[data-copy]')?.addEventListener('click', async () => {
    if (!shown) return;
    const { step } = shown;
    if (!(await copy(totp(GITHUB.secret, step)))) return; // It can still be read.
    copied = step;
    tellTime();
    gauge.querySelector('[data-said]')!.textContent = 'Copied';
    wink(gauge);
  });
}

/** The bar takes over once the first screen is gone. */
export function showBarAfter(gauge: HTMLElement, bar: HTMLElement) {
  new IntersectionObserver(([{ isIntersecting }]) => bar.classList.toggle('is-shown', !isIntersecting)).observe(gauge);
}

/** Writes the codes of a step wherever the page shows one, and draws the big ones. */
function showCodes(step: number, changing: boolean) {
  for (const place of all<HTMLElement>('[data-code]')) {
    const account = ACCOUNTS.find(({ issuer }) => issuer === place.dataset.code)!;
    const code = totp(account.secret, step);
    place.textContent = place.dataset.raw === undefined ? spaced(code) : code;
  }
  const drawn = digits(totp(GITHUB.secret, step));
  const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
  for (const code of all('[data-digits]')) {
    all('path', code).forEach((path, i) => {
      path.setAttribute('d', drawn[i]);
      if (calm) return;
      // Row after row, as a terminal draws them.
      path.animate(
        [{ clipPath: 'inset(0 0 100% 0)' }, { clipPath: 'inset(0)' }],
        { duration: changing ? 350 : 500, delay: i * 45, easing: 'steps(7)', fill: 'backwards' },
      );
    });
  }
}

/** Sir Wink winks, everywhere inside this. */
export function wink(inside: ParentNode) {
  for (const face of all('.wink', inside)) {
    face.classList.add('is-awake');
    setTimeout(() => face.classList.remove('is-awake'), 450);
  }
}

/** What is below the screen rises as it comes into view. Without this script, it is simply there. */
export function riseOnScroll() {
  if (matchMedia('(prefers-reduced-motion: reduce)').matches) return;
  const observer = new IntersectionObserver((entries) => {
    for (const { target, isIntersecting } of entries) {
      if (!isIntersecting) continue;
      target.classList.remove('is-low');
      observer.unobserve(target);
    }
  }, { rootMargin: '0px 0px -10% 0px' });
  for (const element of all('[data-rise]')) {
    if (element.getBoundingClientRect().top < innerHeight) continue;
    element.classList.add('is-low');
    observer.observe(element);
  }
}
