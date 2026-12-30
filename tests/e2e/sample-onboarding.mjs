import { chromium } from 'playwright-core';
import fs from 'node:fs';

const BASE = process.env.BASE_URL || 'http://127.0.0.1:8000';
const stamp = Date.now();
const email = `onboarding-e2e-${stamp}@kiln.test`;
const password = 'password123';
const ordinaryRepoName = `ordinary-${stamp}`;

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

/// Reads the current Inertia page props out of the root element's data-page.
const pageProps = () =>
    page.evaluate(() => JSON.parse(document.querySelector('[data-page]').dataset.page).props);

try {
    step('register a fresh account');
    await page.goto(`${BASE}/register`);
    await page.fill('input[name="name"]', 'Onboarding Runner');
    await page.fill('input[name="email"]', email);
    await page.fill('input[name="password"]', password);
    await page.getByRole('button', { name: 'Create account' }).click();
    await page.waitForURL(`${BASE}/`);

    step('the first-run dashboard empty state explains the loop and offers the sample action');
    await page.getByText('Three steps and your work lands on passing evidence:').waitFor({ timeout: 10_000 });
    await page.getByRole('button', { name: /try a sample repository/i }).waitFor({ timeout: 10_000 });

    step('the command palette offers the sample action and it POSTs to a run page');
    await page.keyboard.press('Control+K');
    await page.fill('input[aria-label="command palette"]', 'sample');
    await page.getByRole('button', { name: /try a sample repository/i }).click();
    await page.waitForURL(/\/builds\/\d+$/);
    const runUrl = page.url();

    const props = await pageProps();
    const sample = props.sample ?? props.repositories?.[0];
    if (!sample?.id) throw new Error(`no sample repository in the dashboard payload: ${JSON.stringify(props).slice(0, 400)}`);
    const repositoryId = sample.id;

    step('the sample run page shows the guided checklist with its first link');
    const checklist = page.getByRole('button', { name: /dismiss/i });
    await checklist.waitFor({ timeout: 10_000 });
    await page.getByText(/open a change request/i).first().waitFor({ timeout: 10_000 });
    await page.locator(`a[href="/repositories/${repositoryId}/change-requests"]`).first().waitFor({ timeout: 10_000 });

    step('the change-request page empty state offers the next action and the sample action');
    await page.goto(`${BASE}/repositories/${repositoryId}/change-requests`);
    await page.getByRole('button', { name: /open a change request/i }).waitFor({ timeout: 10_000 });
    await page.getByRole('button', { name: /try a sample repository/i }).waitFor({ timeout: 10_000 });

    step('open a change request — checklist step 1 in the browser');
    await page.fill('input[name="title"]', `Onboarding change ${stamp}`);
    await page.getByRole('button', { name: 'Open change request' }).click();
    await page.waitForURL(/\/change-requests\/\d+$/);
    const changeRequestId = page.url().split('/').pop();

    step('the run page checklist links edit-in-the-browser and land to that change request');
    await page.goto(runUrl);
    await page
        .locator(`a[href="/change-requests/${changeRequestId}/files"]`)
        .first()
        .waitFor({ timeout: 10_000 });
    await page
        .locator(`a[href="/change-requests/${changeRequestId}"]`)
        .first()
        .waitFor({ timeout: 10_000 });

    step('an ordinary repository never shows the checklist');
    await page.goto(`${BASE}/repositories/new`);
    await page.fill('input[name="name"]', ordinaryRepoName);
    await page.getByRole('button', { name: 'Create repository' }).click();
    await page.waitForURL(/\/repositories\/\d+/);
    const ordinaryUrl = page.url();
    if ((await page.getByRole('button', { name: /dismiss/i }).count()) > 0) {
        throw new Error('the guided checklist rendered on a non-sample repository');
    }
    if ((await page.locator('a[href*="/change-requests/"][href$="/files"]').count()) > 0) {
        throw new Error('a checklist edit link rendered on a non-sample repository');
    }

    step('dismissing the checklist persists across reloads via localStorage and never blocks the page');
    await page.goto(runUrl);
    await page.getByRole('button', { name: /dismiss/i }).click();
    await page.reload();
    await page.waitForURL(/\/builds\/\d+$/);
    if ((await page.getByRole('button', { name: /dismiss/i }).count()) > 0) {
        throw new Error('the checklist reappeared after dismissal and reload');
    }
    await page.goto(`${BASE}/`);
    await page.waitForURL(`${BASE}/`);
    if ((await page.getByRole('button', { name: /dismiss/i }).count()) > 0) {
        throw new Error('the dismissal did not persist to the dashboard');
    }
    // The page still renders its content: dismissal never blocks rendering.
    await page.getByRole('heading', { name: /dashboard/i }).waitFor({ timeout: 10_000 });

    step('the ordinary repository page still renders fine after all of this');
    await page.goto(ordinaryUrl);
    await page.getByRole('heading', { name: new RegExp(ordinaryRepoName, 'i') }).waitFor({ timeout: 10_000 });

    if (pageErrors.length > 0) {
        throw new Error(`page errors during the onboarding journey: ${pageErrors.join('; ')}`);
    }

    console.log('\n✅ sample onboarding journey passed');
} finally {
    await browser.close();
}
