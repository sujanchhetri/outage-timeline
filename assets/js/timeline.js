/** Timeline behaviour: filters, reveals, expanding cards, deep links, counters and the status bar. */
import { reducedMotion } from './motion.js';
const $$ = (sel, root = document) => Array.from(root.querySelectorAll(sel));
let toastTimer = 0;
export function toast(text) {
    const el = document.querySelector('.toast');
    if (!el)
        return;
    el.textContent = text;
    el.classList.add('on');
    window.clearTimeout(toastTimer);
    toastTimer = window.setTimeout(() => el.classList.remove('on'), 2200);
}
export const siteUrl = () => {
    const { origin, pathname } = window.location;
    return origin.startsWith('http') ? origin + pathname : 'https://sujanchhetri.github.io/outage-timeline/';
};
/** Category filter from the chips and from the root cause chart. */
export function startFilters() {
    const chips = $$('.chip');
    const incs = $$('.inc');
    const empty = document.querySelector('.empty');
    const apply = (kind, scroll) => {
        chips.forEach((c) => {
            const on = c.dataset.kind === kind;
            c.classList.toggle('on', on);
            c.setAttribute('aria-pressed', String(on));
        });
        let shown = 0;
        incs.forEach((li) => {
            const show = kind === 'all' || li.dataset.kind === kind;
            li.hidden = !show;
            if (show)
                shown++;
        });
        $$('.year').forEach((y) => {
            y.hidden = !$$('.inc', y).some((li) => !li.hidden);
        });
        $$('.dur').forEach((d) => d.classList.toggle('dim', kind !== 'all' && d.dataset.kind !== kind));
        if (empty)
            empty.hidden = shown > 0;
        if (scroll)
            document.getElementById('timeline')?.scrollIntoView({ behavior: reducedMotion() ? 'auto' : 'smooth' });
        window.dispatchEvent(new Event('scroll'));
    };
    chips.forEach((c) => c.addEventListener('click', () => apply(c.classList.contains('on') && c.dataset.kind !== 'all' ? 'all' : c.dataset.kind ?? 'all', false)));
    $$('.cause-btn').forEach((b) => b.addEventListener('click', () => apply(b.dataset.kind ?? 'all', true)));
}
/** Fade elements in as they scroll into view. */
export function startReveal(sel) {
    const els = $$(sel);
    if (reducedMotion() || !('IntersectionObserver' in window)) {
        els.forEach((e) => e.classList.add('in'));
        return;
    }
    const io = new IntersectionObserver((entries) => {
        for (const e of entries) {
            if (e.isIntersecting) {
                e.target.classList.add('in');
                io.unobserve(e.target);
            }
        }
    }, { rootMargin: '0px 0px -8% 0px', threshold: 0.08 });
    els.forEach((e) => io.observe(e));
}
/** Expand / collapse cards. Opening a card announces it so the bingo board can tick it off. */
export function setOpen(li, open) {
    const btn = li.querySelector('.open');
    const det = li.querySelector('.details');
    if (!btn || !det)
        return;
    btn.setAttribute('aria-expanded', String(open));
    det.hidden = !open;
    if (open)
        li.dispatchEvent(new CustomEvent('incident:open', { bubbles: true, detail: li.id.replace(/^o-/, '') }));
}
export function startCards() {
    $$('.inc').forEach((li) => {
        const btn = li.querySelector('.open');
        const head = li.querySelector('.card-head');
        btn?.addEventListener('click', (e) => {
            e.stopPropagation();
            setOpen(li, btn.getAttribute('aria-expanded') !== 'true');
        });
        head?.addEventListener('click', (e) => {
            if (e.target.closest('a,button,input,label'))
                return;
            if (window.getSelection()?.toString())
                return;
            btn?.click();
        });
    });
    $$('.act.copy').forEach((b) => b.addEventListener('click', async () => {
        const url = siteUrl() + (b.dataset.href ?? '');
        try {
            await navigator.clipboard.writeText(url);
            toast('Link copied');
        }
        catch {
            toast(url);
        }
        history.replaceState(null, '', b.dataset.href ?? '');
    }));
}
/** #o-<id> links open, scroll to and flash the incident. */
export function startDeepLinks() {
    const go = () => {
        const id = decodeURIComponent(window.location.hash.slice(1));
        if (!id.startsWith('o-'))
            return;
        const li = document.getElementById(id);
        if (!li || !li.classList.contains('inc'))
            return;
        if (li.hidden)
            document.querySelector('.chip[data-kind="all"]')?.click();
        li.classList.add('in');
        setOpen(li, true);
        li.classList.remove('target');
        void li.offsetWidth;
        li.classList.add('target');
        window.setTimeout(() => li.scrollIntoView({ behavior: reducedMotion() ? 'auto' : 'smooth', block: 'start' }), 60);
        window.setTimeout(() => li.classList.remove('target'), 3200);
    };
    window.addEventListener('hashchange', go);
    go();
}
/** Scroll-driven: page progress bar, timeline spine fill, the current-year link and the "active" incident dot. */
export function startScroll() {
    const bar = document.querySelector('.scrollbar');
    const tl = document.querySelector('.timeline');
    const years = $$('.years a');
    let ticking = false;
    const update = () => {
        ticking = false;
        const max = document.documentElement.scrollHeight - window.innerHeight;
        bar?.style.setProperty('--p', String(max > 0 ? window.scrollY / max : 0));
        if (tl) {
            const r = tl.getBoundingClientRect();
            const mid = window.innerHeight * 0.55;
            const fill = Math.min(1, Math.max(0, (mid - r.top) / r.height));
            tl.style.setProperty('--fill', fill.toFixed(4));
            let cur = '';
            $$('.year').forEach((y) => {
                if (!y.hidden && y.getBoundingClientRect().top < mid)
                    cur = y.id;
            });
            years.forEach((a) => a.classList.toggle('cur', a.getAttribute('href') === `#${cur}`));
            $$('.inc').forEach((li) => {
                const b = li.getBoundingClientRect();
                li.classList.toggle('hit', !li.hidden && b.top < mid && b.bottom > mid);
            });
        }
    };
    window.addEventListener('scroll', () => {
        if (!ticking) {
            ticking = true;
            requestAnimationFrame(update);
        }
    }, { passive: true });
    window.addEventListener('resize', update);
    update();
}
/** Count the hero numbers up when they come into view. */
export function startCounters() {
    const els = $$('[data-count]');
    if (reducedMotion())
        return;
    const run = (el) => {
        const end = Number(el.dataset.count);
        if (!Number.isFinite(end))
            return;
        const t0 = performance.now();
        const dur = 1400;
        const step = (t) => {
            const k = Math.min(1, (t - t0) / dur);
            el.textContent = Math.round(end * (1 - Math.pow(1 - k, 3))).toLocaleString('en');
            if (k < 1)
                requestAnimationFrame(step);
        };
        requestAnimationFrame(step);
    };
    const io = new IntersectionObserver((entries) => {
        for (const e of entries) {
            if (e.isIntersecting) {
                run(e.target);
                io.unobserve(e.target);
            }
        }
    });
    els.forEach((e) => io.observe(e));
}
/** UTC clock and the incident ticker in the hero. */
export function startStatus() {
    const clock = document.querySelector('[data-clock]');
    const tick = () => {
        if (clock)
            clock.textContent = `UTC ${new Date().toISOString().slice(11, 19)}`;
    };
    tick();
    window.setInterval(tick, 1000);
    const lines = $$('.ticker li');
    lines.forEach((l, i) => window.setTimeout(() => l.classList.add('on'), reducedMotion() ? 0 : 300 + i * 380));
}
