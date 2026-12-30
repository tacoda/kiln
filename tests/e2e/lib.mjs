// Shared e2e supports for the responsive-shell oracle: browser launch,
// account sign-in, and the 390px shell diagnostics used by every step.
// User-facing wording only; no production symbols.

import { chromium } from 'playwright-core';
import fs from 'node:fs';

export const BASE_URL = process.env.BASE_URL || 'http://127.0.0.1:8000';

export const PHONE_VIEWPORT = { width: 390, height: 844 };

const chromeCandidates = [
    process.env.CHROME_PATH,
    '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
    '/usr/bin/google-chrome',
    '/usr/bin/chromium',
    '/usr/bin/chromium-browser',
].filter(Boolean);

export function resolveExecutablePath() {
    const executablePath = chromeCandidates.find((path) => fs.existsSync(path));
    if (!executablePath) {
        throw new Error('No Chrome/Chromium found. Set CHROME_PATH to the browser binary.');
    }
    return executablePath;
}

export async function launchBrowser() {
    return chromium.launch({ executablePath: resolveExecutablePath(), headless: true });
}

export function step(message) {
    console.log(`\n→ ${message}`);
}

export function assert(condition, message) {
    if (!condition) {
        throw new Error(message);
    }
}

// Reads the observable shell facts at the current viewport: whether a top bar
// and a menu button are shown instead of the fixed sidebar, the main
// landmark's left margin, horizontal page overflow, landmark and skip-link
// counts. Pure observation; the oracle asserts on the returned numbers.
export async function shellDiagnostics(page) {
    return page.evaluate(() => {
        const main = document.querySelector('main');
        const skipLink = document.querySelector('a[href="#main-content"]');
        const firstFocusable = document.querySelector(
            'a[href], button, input, select, textarea, [tabindex]:not([tabindex="-1"])',
        );
        return {
            scrollWidth: document.documentElement.scrollWidth,
            viewportWidth: window.innerWidth,
            mainCount: document.querySelectorAll('main').length,
            mainMarginLeft: main ? getComputedStyle(main).marginLeft : null,
            topBarCount: document.querySelectorAll('header').length,
            topBarVisible: [...document.querySelectorAll('header')].some((el) => el.getBoundingClientRect().width > 0),
            sidebarVisible: [...document.querySelectorAll('aside')].some((el) => el.getBoundingClientRect().width > 0),
            menuButtonCount: [...document.querySelectorAll('button')].filter(
                (el) => /menu/i.test(el.getAttribute('aria-label') || '') || /menu/i.test(el.textContent || ''),
            ).length,
            skipLinkCount: skipLink ? 1 : 0,
            firstFocusableIsSkipLink: firstFocusable ? firstFocusable === skipLink : false,
            mainHasContentId: !!document.querySelector('main#main-content'),
        };
    });
}

export function formatDiagnostics(diagnostics) {
    return Object.entries(diagnostics)
        .map(([key, value]) => `${key}=${value}`)
        .join(' ');
}

// Registers a fresh account through the real form and lands on the home
// route, exactly like a person signing up on a phone.
export async function registerAndSignIn(page, base, name = 'E2E Shell') {
    const stamp = Date.now();
    const email = `e2e-shell-${stamp}@kiln.test`;
    const password = 'password123';

    await page.goto(`${base}/register`);
    await page.fill('input[name="name"]', name);
    await page.fill('input[name="email"]', email);
    await page.fill('input[name="password"]', password);
    await page.getByRole('button', { name: 'Create account' }).click();
    await page.waitForURL(`${base}/`);

    return { name, email, password };
}

// Reads the unread-notifications count the server shares with every page,
// from the page JSON the app mirrors onto the root element's data-page
// attribute (the boot script's own attribute is consumed at startup). Null
// when the document does not carry one.
export async function unreadCountProp(page) {
    return page.evaluate(() => {
        const mirror = document.querySelector('#app[data-page]') ?? document.querySelector('script[data-page]');
        const raw = mirror && (mirror.getAttribute('data-page') || mirror.textContent);
        if (!raw) return null;
        try {
            const pageJson = JSON.parse(raw);
            const value = pageJson.props && pageJson.props.notifications && pageJson.props.notifications.unread_count;
            return typeof value === 'number' ? value : null;
        } catch {
            return null;
        }
    });
}

// Reads the shell navigation facts at the current URL: the links marked
// current (aria-current="page") in the whole document, and per shell region
// (top bar, sidebar, open drawer) the notifications link with the label of
// its numeric unread badge (null when no badge is rendered) plus the current
// hrefs inside that region's nav.
export async function shellNavDiagnostics(page) {
    return page.evaluate(() => {
        const region = (root) => {
            if (!root) return null;
            const link = root.querySelector('a[href="/notifications"]');
            let badgeLabel = null;
            if (link) {
                const badge = [...link.querySelectorAll('*')].find(
                    (el) => el.children.length === 0 && /^\d+(\+)?$/.test((el.textContent || '').trim()),
                );
                badgeLabel = badge ? badge.textContent.trim() : null;
            }
            const nav = root.matches('nav') ? root : root.querySelector('nav[aria-label="main"]');
            return {
                notificationsLink: !!link,
                badgeLabel,
                currentHrefs: nav
                    ? [...nav.querySelectorAll('a[aria-current="page"]')].map((a) => a.getAttribute('href'))
                    : [],
            };
        };
        return {
            currentHrefs: [...document.querySelectorAll('a[aria-current="page"]')].map((a) => a.getAttribute('href')),
            topBar: region(document.querySelector('header')),
            sidebar: region(document.querySelector('aside')),
            drawer: region(document.querySelector('[role="dialog"]')),
        };
    });
}

// Reads the open command palette's observable facts: the dialog's modal
// flag and accessible name, the labelled input, where focus sits, the
// listbox/option structure with the keyboard selection exposed through the
// input's aria-activedescendant, and the visible destination texts. Pure
// observation; the oracle asserts on the returned fields.
export async function paletteDiagnostics(page) {
    return page.evaluate(() => {
        const dialog = document.querySelector('[role="dialog"]');
        if (!dialog) return { open: false };
        const input = dialog.querySelector('input');
        const labelledBy = dialog.getAttribute('aria-labelledby');
        const labelledByText = labelledBy
            ? labelledBy
                  .split(/\s+/)
                  .map((id) => (document.getElementById(id)?.textContent || '').trim())
                  .join(' ')
                  .trim()
            : '';
        const active = document.activeElement;
        const listboxes = [...dialog.querySelectorAll('[role="listbox"]')];
        const options = listboxes.length > 0 ? [...listboxes[0].querySelectorAll('[role="option"]')] : [];
        const activeDescendant = input ? input.getAttribute('aria-activedescendant') : null;
        const selected = activeDescendant ? document.getElementById(activeDescendant) : null;
        const focusableCount = dialog.querySelectorAll(
            'a[href], button, input, select, textarea, [tabindex]:not([tabindex="-1"])',
        ).length;
        const textOf = (el) => (el ? (el.textContent || '').replace(/\s+/g, ' ').trim() : null);
        return {
            open: true,
            ariaModal: dialog.getAttribute('aria-modal'),
            ariaLabel: dialog.getAttribute('aria-label'),
            ariaLabelledby: labelledBy,
            dialogName: labelledByText || dialog.getAttribute('aria-label') || '',
            inputAriaLabel: input ? input.getAttribute('aria-label') : null,
            focusInside: !!active && dialog.contains(active),
            focusIsInput: !!input && active === input,
            focusableCount,
            listboxCount: listboxes.length,
            optionCount: options.length,
            optionTexts: options.map(textOf),
            activeDescendant,
            selectedOptionRole: selected ? selected.getAttribute('role') : null,
            selectedOptionText: textOf(selected),
            selectedInsideDialog: !!selected && dialog.contains(selected),
        };
    });
}

// Presses ArrowDown until the palette selection (read through the input's
// aria-activedescendant) lands on an option whose text matches `pattern`.
// Returns the selected option's text, or null when no option matches.
export async function movePaletteSelectionTo(page, pattern, maxPresses = 40) {
    for (let i = 0; i <= maxPresses; i += 1) {
        const state = await paletteDiagnostics(page);
        if (state.optionCount === 0) return null;
        if (state.selectedOptionText && pattern.test(state.selectedOptionText)) return state.selectedOptionText;
        if (i === maxPresses) return null;
        await page.keyboard.press('ArrowDown');
    }
    return null;
}

// Reads the phone-width fit facts of the current page: the document's own
// scroll width, every element that sticks out past the screen edge or whose
// content is clipped by the shell instead of wrapping, stacking, or scrolling
// inside its own container, every tab row and whether it fits its own width,
// and every code/diff block that is wider than its box (which must then
// scroll inside its own container). Pure observation; the oracle asserts on
// the returned fields.
export async function routeOverflowDiagnostics(page) {
    return page.evaluate(() => {
        const viewport = window.innerWidth;
        const doc = document.documentElement;
        const isScroller = (el) => {
            const ox = getComputedStyle(el).overflowX;
            return ox === 'auto' || ox === 'scroll';
        };
        const describe = (el) => {
            let sel = el.tagName.toLowerCase();
            if (el.id) sel += `#${el.id}`;
            const role = el.getAttribute('role');
            if (role) sel += `[role="${role}"]`;
            const text = (el.textContent || '').replace(/\s+/g, ' ').trim().slice(0, 48);
            return text ? `${sel} "${text}"` : sel;
        };
        // True when some ancestor (optionally the element itself) is a
        // horizontal self-scrolling box, so this element's overflow stays
        // reachable by scrolling that box instead of leaking toward the page.
        const insideScroller = (el, includeSelf = false) => {
            let node = includeSelf ? el : el.parentElement;
            while (node && node !== doc) {
                if (isScroller(node)) return true;
                node = node.parentElement;
            }
            return false;
        };
        const exposedOverflow = [];
        for (const el of document.querySelectorAll('body *')) {
            const rect = el.getBoundingClientRect();
            if (rect.width === 0 && rect.height === 0) continue;
            if (typeof el.checkVisibility === 'function' && !el.checkVisibility({ checkVisibilityCSS: true })) continue;
            const sticksOut = rect.right > viewport + 1 || rect.left < -1;
            const ownOx = getComputedStyle(el).overflowX;
            const contentClippedByShell = ownOx === 'visible' && el.scrollWidth > el.clientWidth + 1;
            if ((sticksOut && !insideScroller(el)) || (contentClippedByShell && !insideScroller(el, true))) {
                exposedOverflow.push({
                    element: describe(el),
                    right: Math.round(rect.right),
                    left: Math.round(rect.left),
                    scrollWidth: el.scrollWidth,
                    clientWidth: el.clientWidth,
                });
            }
        }
        const tabRows = [...document.querySelectorAll('[role="tablist"]')].map((tablist) => ({
            element: describe(tablist),
            scrollWidth: tablist.scrollWidth,
            clientWidth: tablist.clientWidth,
            fits: tablist.scrollWidth <= tablist.clientWidth + 1,
        }));
        const wideCodeBlocks = [...document.querySelectorAll('pre, .cm-editor')]
            .filter((el) => el.scrollWidth > el.clientWidth + 1)
            .map((el) => ({
                element: describe(el),
                scrollWidth: el.scrollWidth,
                clientWidth: el.clientWidth,
                selfScrolling: isScroller(el) || insideScroller(el),
                fitsViewport: el.getBoundingClientRect().right <= viewport + 1,
            }));
        return {
            scrollWidth: doc.scrollWidth,
            viewportWidth: viewport,
            exposedOverflow,
            tabRows,
            wideCodeBlocks,
        };
    });
}

// Reads the account block of a shell region (the sidebar or the open
// drawer): whether the region's last block shows the signed-in user's name
// and email and holds the sign-out control, i.e. the account area is pinned
// to the bottom of the region.
export async function userBlockAtBottom(page, regionSelector, name, email) {
    return page.evaluate(
        ({ selector, name, email }) => {
            const region = document.querySelector(selector);
            if (!region) return { present: false, atBottom: false, signOut: false };
            const last = region.lastElementChild;
            const signOutForm = region.querySelector('form[action="/logout"]');
            const showsAccount = !!last && last.textContent.includes(name) && last.textContent.includes(email);
            return {
                present: showsAccount,
                atBottom: showsAccount && !!signOutForm && last.contains(signOutForm),
                signOut: !!signOutForm && /sign out/i.test(signOutForm.textContent || ''),
            };
        },
        { selector: regionSelector, name, email },
    );
}
