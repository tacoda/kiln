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
            topBarVisible: [...document.querySelectorAll('header')].some(
                (el) => el.getBoundingClientRect().width > 0,
            ),
            sidebarVisible: [...document.querySelectorAll('aside')].some(
                (el) => el.getBoundingClientRect().width > 0,
            ),
            menuButtonCount: [...document.querySelectorAll('button')].filter((el) =>
                /menu/i.test(el.getAttribute('aria-label') || '') || /menu/i.test(el.textContent || ''),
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
// from the page JSON embedded in the document. Null when the document does
// not carry one.
export async function unreadCountProp(page) {
    return page.evaluate(() => {
        const script = document.querySelector('script[data-page]');
        if (!script || !script.textContent) return null;
        try {
            const pageJson = JSON.parse(script.textContent);
            const value =
                pageJson.props && pageJson.props.notifications && pageJson.props.notifications.unread_count;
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
            currentHrefs: [...document.querySelectorAll('a[aria-current="page"]')].map((a) =>
                a.getAttribute('href'),
            ),
            topBar: region(document.querySelector('header')),
            sidebar: region(document.querySelector('aside')),
            drawer: region(document.querySelector('[role="dialog"]')),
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
