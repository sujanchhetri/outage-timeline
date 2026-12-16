/** Entry point for the outage timeline page. */
import { startBingo } from './bingo.js';
import { startShare } from './share.js';
import { startCards, startCounters, startDeepLinks, startFilters, startReveal, startScroll, startStatus } from './timeline.js';

document.documentElement.classList.add('js');
startStatus();
startFilters();
startCards();
startReveal('.inc, .reveal');
startCounters();
startScroll();
startBingo();
startShare();
startDeepLinks();
