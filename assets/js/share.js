/**
 * A square 1080×1080 incident card for any outage, drawn on a canvas in a dialog,
 * ready to download, send through the share sheet (with the image where allowed) or link to.
 */
import { siteUrl } from './timeline.js';
const SITE = 'sujanchhetri.github.io/outage-timeline';
const MONO = '"JetBrains Mono", ui-monospace, Menlo, Consolas, monospace';
const SANS = '"Space Grotesk", system-ui, sans-serif';
function wrap(c, text, maxWidth) {
    const lines = [];
    let line = '';
    for (const w of text.split(' ')) {
        const test = line ? `${line} ${w}` : w;
        if (c.measureText(test).width > maxWidth && line) {
            lines.push(line);
            line = w;
        }
        else
            line = test;
    }
    if (line)
        lines.push(line);
    return lines;
}
function fit(c, text, weight, family, start, min, max) {
    let size = start;
    c.font = `${weight} ${size}px ${family}`;
    while (c.measureText(text).width > max && size > min) {
        size -= 4;
        c.font = `${weight} ${size}px ${family}`;
    }
    return size;
}
function draw(canvas, m) {
    const c = canvas.getContext('2d');
    if (!c)
        return;
    const S = canvas.width;
    const P = 72;
    // Dark room with a faint grid and a red glow.
    c.fillStyle = '#07090c';
    c.fillRect(0, 0, S, S);
    c.strokeStyle = 'rgba(255,255,255,0.045)';
    c.lineWidth = 1;
    for (let x = 0; x <= S; x += 54) {
        c.beginPath();
        c.moveTo(x + 0.5, 0);
        c.lineTo(x + 0.5, S);
        c.stroke();
        c.beginPath();
        c.moveTo(0, x + 0.5);
        c.lineTo(S, x + 0.5);
        c.stroke();
    }
    const glow = c.createRadialGradient(S * 0.85, S * 0.1, 10, S * 0.85, S * 0.1, S * 0.8);
    glow.addColorStop(0, 'rgba(255,59,59,0.28)');
    glow.addColorStop(1, 'rgba(255,59,59,0)');
    c.fillStyle = glow;
    c.fillRect(0, 0, S, S);
    for (let y = 0; y < S; y += 4) {
        c.fillStyle = 'rgba(0,0,0,0.12)';
        c.fillRect(0, y, S, 1);
    }
    // Alert band.
    c.fillStyle = '#ff3b3b';
    c.fillRect(0, 0, S, 92);
    c.fillStyle = '#07090c';
    c.font = `800 34px ${MONO}`;
    c.fillText(`● INCIDENT REPORT · INC-${m.n.padStart(3, '0')}`, P, 60);
    c.textAlign = 'right';
    c.font = `600 28px ${MONO}`;
    c.fillText('SEV-1', S - P, 60);
    c.textAlign = 'left';
    // Company + date + category.
    c.fillStyle = '#8a97a6';
    c.font = `600 30px ${MONO}`;
    c.fillText(m.date.toUpperCase(), P, 170);
    c.fillStyle = '#e8edf2';
    fit(c, m.company.toUpperCase(), '800', MONO, 52, 30, S - P * 2);
    c.fillText(m.company.toUpperCase(), P, 236);
    c.font = `700 26px ${MONO}`;
    const tag = m.cat.toUpperCase();
    const tw = c.measureText(tag).width + 36;
    c.strokeStyle = m.color;
    c.lineWidth = 3;
    c.strokeRect(P, 266, tw, 50);
    c.fillStyle = m.color;
    c.fillText(tag, P + 18, 301);
    // Huge stat.
    const size = fit(c, m.stat, '800', MONO, 230, 100, S - P * 2);
    c.save();
    c.shadowColor = m.color;
    c.shadowBlur = 50;
    c.fillStyle = m.color;
    const statY = 330 + size * 0.92;
    c.fillText(m.stat, P - 6, statY);
    c.restore();
    c.fillStyle = '#c9d2db';
    c.font = `500 34px ${MONO}`;
    const sl = wrap(c, m.statLabel, S - P * 2).slice(0, 2);
    sl.forEach((l, i) => c.fillText(l, P, statY + 56 + i * 44));
    // Title.
    c.fillStyle = '#ffffff';
    c.font = `700 58px ${SANS}`;
    const lines = wrap(c, m.title, S - P * 2).slice(0, 3);
    let y = S - 190 - (lines.length - 1) * 68;
    for (const l of lines) {
        c.fillText(l, P, y);
        y += 68;
    }
    // Duration + URL.
    c.fillStyle = '#ffb020';
    c.font = `600 26px ${MONO}`;
    const dl = wrap(c, `⏱ DURATION: ${m.duration}`, S - P * 2)[0] ?? '';
    c.fillText(dl, P, S - 112);
    c.strokeStyle = '#1f2832';
    c.lineWidth = 2;
    c.beginPath();
    c.moveTo(P, S - 82);
    c.lineTo(S - P, S - 82);
    c.stroke();
    c.fillStyle = '#5c6977';
    c.font = `500 26px ${MONO}`;
    fit(c, `${SITE}/#o-${m.id}`, '500', MONO, 26, 16, S - P * 2);
    c.fillText(`${SITE}/#o-${m.id}`, P, S - 42);
}
export function startShare() {
    const dlg = document.querySelector('dialog.sharer');
    const canvas = dlg?.querySelector('canvas');
    const msg = dlg?.querySelector('.dlg-msg');
    if (!dlg || !canvas)
        return;
    let current = null;
    const say = (t) => {
        if (msg)
            msg.textContent = t;
    };
    const link = (m) => `${siteUrl()}#o-${m.id}`;
    document.querySelectorAll('.inc .share').forEach((btn) => {
        btn.addEventListener('click', async () => {
            const li = btn.closest('.inc');
            if (!li)
                return;
            current = {
                id: li.id.replace(/^o-/, ''),
                n: li.dataset.n ?? '0',
                company: li.dataset.company ?? '',
                title: li.dataset.title ?? '',
                stat: li.dataset.stat ?? '',
                statLabel: li.dataset.statLabel ?? '',
                date: li.querySelector('time')?.textContent ?? '',
                duration: li.dataset.duration ?? '',
                cat: li.dataset.cat ?? '',
                color: getComputedStyle(li).getPropertyValue('--c').trim() || '#ff3b3b',
            };
            try {
                await document.fonts?.ready;
            }
            catch {
                /* draw with fallback fonts */
            }
            draw(canvas, current);
            say('');
            dlg.showModal();
        });
    });
    dlg.querySelector('[data-close]')?.addEventListener('click', () => dlg.close());
    dlg.addEventListener('click', (e) => {
        if (e.target === dlg)
            dlg.close();
    });
    const blob = () => new Promise((r) => canvas.toBlob(r, 'image/png'));
    dlg.querySelectorAll('[data-act]').forEach((b) => b.addEventListener('click', async () => {
        if (!current)
            return;
        try {
            if (b.dataset.act === 'download') {
                const file = await blob();
                if (!file)
                    return;
                const a = document.createElement('a');
                a.href = URL.createObjectURL(file);
                a.download = `outage-${current.id}.png`;
                document.body.append(a);
                a.click();
                a.remove();
                window.setTimeout(() => URL.revokeObjectURL(a.href), 2000);
                say('Image saved.');
            }
            else if (b.dataset.act === 'share') {
                const file = await blob();
                const data = { title: `${current.company}: ${current.title}`, text: `${current.company}, ${current.date}: ${current.title} 🚨`, url: link(current) };
                const f = file ? new File([file], `outage-${current.id}.png`, { type: 'image/png' }) : null;
                if (f && navigator.canShare?.({ files: [f] }))
                    data.files = [f];
                if (navigator.share) {
                    await navigator.share(data);
                    say('Shared.');
                }
                else {
                    await navigator.clipboard.writeText(link(current));
                    say("Sharing isn't available here, so the link was copied instead.");
                }
            }
            else {
                await navigator.clipboard.writeText(link(current));
                say('Link copied.');
            }
        }
        catch (e) {
            if (e?.name !== 'AbortError')
                say("That didn't work in this browser. Try Download.");
        }
    }));
}
