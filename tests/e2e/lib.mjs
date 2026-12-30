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
export async function registerAndSignIn(page, base) {
    const stamp = Date.now();
    const email = `e2e-shell-${stamp}@kiln.test`;
    const password = 'password123';

    await page.goto(`${base}/register`);
    await page.fill('input[name="name"]', 'E2E Shell');
    await page.fill('input[name="email"]', email);
    await page.fill('input[name="password"]', password);
    await page.getByRole('button', { name: 'Create account' }).click();
    await page.waitForURL(`${base}/`);

    return { email, password };
}
