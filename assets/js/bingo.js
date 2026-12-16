/**
 * On-call bingo: a board of every incident. Opening a card (or tapping a square)
 * marks it read. A full row or column is a bingo. State lives in localStorage.
 */
import { toast } from './timeline.js';
const KEY = 'outage-timeline:read';
const COLS = 5;
function load() {
    try {
        const raw = window.localStorage.getItem(KEY);
        const arr = raw ? JSON.parse(raw) : [];
        return new Set(Array.isArray(arr) ? arr.filter((x) => typeof x === 'string') : []);
    }
    catch {
        return new Set();
    }
}
function save(s) {
    try {
        window.localStorage.setItem(KEY, JSON.stringify([...s]));
    }
    catch {
        /* storage may be blocked; the board still works for this visit */
    }
}
export function startBingo() {
    const board = document.querySelector('.board');
    if (!board)
        return;
    const cells = Array.from(board.querySelectorAll('.cell'));
    const msg = document.querySelector('.bingo-msg');
    const meter = document.querySelector('.meter span');
    const valid = new Set(cells.map((c) => c.dataset.id).filter((x) => !!x));
    const total = valid.size;
    const read = load();
    for (const id of [...read])
        if (!valid.has(id))
            read.delete(id);
    const rows = Math.ceil(cells.length / COLS);
    const marked = (i) => {
        const c = cells[i];
        if (!c)
            return false;
        return c.classList.contains('free') || read.has(c.dataset.id ?? '');
    };
    const lines = () => {
        const out = [];
        for (let r = 0; r < rows; r++)
            out.push(Array.from({ length: COLS }, (_, c) => r * COLS + c));
        for (let c = 0; c < COLS; c++)
            out.push(Array.from({ length: rows }, (_, r) => r * COLS + c));
        return out.filter((l) => l.every((i) => i < cells.length));
    };
    let done = new Set(lines().filter((l) => l.every(marked)).map((l) => l.join(',')));
    const render = () => {
        cells.forEach((c) => {
            const id = c.dataset.id;
            if (id)
                c.setAttribute('aria-pressed', String(read.has(id)));
        });
        document.querySelectorAll('.inc').forEach((li) => {
            const id = li.id.replace(/^o-/, '');
            const on = read.has(id);
            li.classList.toggle('done', on);
            const box = li.querySelector('input.read');
            if (box)
                box.checked = on;
        });
        document.querySelectorAll('[data-read-count]').forEach((e) => (e.textContent = String(read.size)));
        if (meter)
            meter.style.width = `${total ? (read.size / total) * 100 : 0}%`;
        const complete = lines().filter((l) => l.every(marked));
        if (msg) {
            if (read.size === total && total > 0)
                msg.textContent = 'Full house. Every postmortem read. You are now the on-call lead.';
            else if (complete.length)
                msg.textContent = `BINGO × ${complete.length}. ${total - read.size} postmortems left.`;
            else
                msg.textContent = read.size ? `${read.size} read. Finish a row or column for bingo.` : '';
        }
    };
    const celebrate = () => {
        const now = lines().filter((l) => l.every(marked));
        const fresh = now.filter((l) => !done.has(l.join(',')));
        for (const l of fresh) {
            l.forEach((i, k) => {
                const c = cells[i];
                if (!c)
                    return;
                window.setTimeout(() => {
                    c.classList.remove('line');
                    void c.offsetWidth;
                    c.classList.add('line');
                }, k * 70);
            });
        }
        if (fresh.length)
            toast('BINGO! 🚨 A full line of postmortems read');
        done = new Set(now.map((l) => l.join(',')));
    };
    const set = (id, on) => {
        if (!valid.has(id) || read.has(id) === on)
            return;
        if (on)
            read.add(id);
        else
            read.delete(id);
        save(read);
        render();
        celebrate();
    };
    cells.forEach((c) => {
        const id = c.dataset.id;
        if (!id)
            return;
        c.addEventListener('click', () => set(id, !read.has(id)));
    });
    document.addEventListener('incident:open', (e) => set(String(e.detail), true));
    document.querySelectorAll('input.read').forEach((box) => box.addEventListener('change', () => set(box.dataset.id ?? '', box.checked)));
    document.querySelector('.reset')?.addEventListener('click', () => {
        if (!read.size)
            return;
        if (!window.confirm('Clear your on-call bingo board?'))
            return;
        read.clear();
        save(read);
        done = new Set(lines().filter((l) => l.every(marked)).map((l) => l.join(',')));
        render();
        toast('Board cleared');
    });
    render();
}
