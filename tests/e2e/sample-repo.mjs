import { chromium } from 'playwright-core';
import fs from 'node:fs';

const BASE = process.env.BASE_URL || 'http://127.0.0.1:8000';
const stamp = Date.now();
const email = `sample-e2e-${stamp}@kiln.test`;
const password = 'password123';

const candidates = [
    process.env.CHROME_PATH,
    '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
    '/usr/bin/google-chrome',
    '/usr/bin/chromium',
    '/usr/bin/chromium-browser',
].filter(Boolean);

const executablePath = candidates.find((path) => fs.existsSync(path));

if (!executablePath) {
    throw new Error('No Chrome/Chromium found. Set CHROME_PATH to the browser binary.');
}

const browser = await chromium.launch({ executablePath, headless: true });
const context = await browser.newContext({ viewport: { width: 1440, height: 900 } });
const page = await context.newPage();

const pageErrors = [];
page.on('pageerror', (error) => pageErrors.push(error.message));

const step = (message) => console.log(`\n→ ${message}`);

try {
    step('register a fresh account');
    await page.goto(`${BASE}/register`);
    await page.fill('input[name="name"]', 'Sample Runner');
    await page.fill('input[name="email"]', email);
    await page.fill('input[name="password"]', password);
    await page.getByRole('button', { name: 'Create account' }).click();
    await page.waitForURL(`${BASE}/`);

    step('click "Try a sample repository" once');
    // The sample action is a plain form POST to the public route; send it the
    // way the page's own forms do, with the XSRF cookie's token.
    const cookies = await context.cookies(BASE);
    const xsrf = cookies.find((cookie) => cookie.name === 'XSRF-TOKEN');
    if (!xsrf) throw new Error('no XSRF-TOKEN cookie after registering');

    const clicked = await page.evaluate(async (token) => {
        const response = await fetch('/sample-repository', {
            method: 'POST',
            credentials: 'include',
            headers: {
                'X-XSRF-TOKEN': token,
                'X-Requested-With': 'XMLHttpRequest',
                Accept: 'text/html, application/xhtml+xml',
            },
        });
        // The 303 to the run page is followed; the final URL is the run page.
        return { url: response.url, status: response.status };
    }, decodeURIComponent(xsrf.value));

    if (clicked.status !== 200 || !/\/builds\/\d+/.test(clicked.url)) {
        throw new Error(`the sample click did not land on a run page: ${clicked.status} ${clicked.url}`);
    }
    const buildUrl = clicked.url;

    step('watch the run pass');
    await page.goto(buildUrl);
    await page
        .locator('span')
        .filter({ hasText: /^succeeded$/ })
        .first()
        .waitFor({ state: 'visible', timeout: 90_000 });

    step('click once more — no duplicate');
    const again = await page.evaluate(async (token) => {
        const response = await fetch('/sample-repository', {
            method: 'POST',
            credentials: 'include',
            headers: {
                'X-XSRF-TOKEN': token,
                'X-Requested-With': 'XMLHttpRequest',
                Accept: 'text/html, application/xhtml+xml',
            },
        });
        return { url: response.url, status: response.status };
    }, decodeURIComponent(xsrf.value));
    if (again.url !== buildUrl) {
        throw new Error(`the second click landed on ${again.url}, not the existing run ${buildUrl}`);
    }

    if (pageErrors.length > 0) {
        throw new Error(`browser errors: ${pageErrors.join('; ')}`);
    }

    console.log(`\n✓ sample journey passed: ${buildUrl}`);
} catch (error) {
    await page.screenshot({ path: 'tests/e2e/sample-repo-failure.png', fullPage: true });
    console.error(`\n✗ ${error.message}`);
    console.error(`   page: ${page.url()}`);
    if (pageErrors.length > 0) {
        console.error(`   browser errors: ${pageErrors.join('; ')}`);
    }
    console.error(`   screenshot: tests/e2e/sample-repo-failure.png`);
    process.exitCode = 1;
} finally {
    await browser.close();
}
