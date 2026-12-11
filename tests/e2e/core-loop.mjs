import { chromium } from 'playwright-core';
import fs from 'node:fs';

const BASE = process.env.BASE_URL || 'http://127.0.0.1:8000';
const stamp = Date.now();
const email = `e2e-${stamp}@kiln.test`;
const password = 'password123';
const repoName = `e2e-${stamp}`;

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
    step('register');
    await page.goto(`${BASE}/register`);
    await page.fill('input[name="name"]', 'E2E Runner');
    await page.fill('input[name="email"]', email);
    await page.fill('input[name="password"]', password);
    await page.getByRole('button', { name: 'Create account' }).click();
    await page.waitForURL(`${BASE}/`);

    step('create a repository');
    await page.fill('input[name="name"]', repoName);
    await page.fill('input[name="description"]', 'core loop e2e');
    await page.fill('textarea[name="commands"]', 'echo building');
    await page.getByRole('button', { name: 'Create repository' }).click();
    await page.waitForURL(/\/repositories\/\d+/);

    const repositoryUrl = page.url();

    step('open a change request');
    await page.fill('input[name="title"]', `E2E change ${stamp}`);
    await page.getByRole('button', { name: 'Open change request' }).click();
    await page.waitForURL(/\/change-requests\/\d+/);
    const changeRequestUrl = page.url();
    const changeRequestId = changeRequestUrl.split('/').pop();

    step('open the worktree');
    await page.getByRole('link', { name: 'open the worktree' }).click();
    await page.waitForURL(/\/change-requests\/\d+\/files/);

    step('select README.md and edit it');
    await page.getByRole('button', { name: 'README.md' }).click();
    await page.locator('.cm-content').waitFor();
    await page.locator('.cm-content').click();
    await page.keyboard.press('Control+End');
    await page.keyboard.type(`\n\nE2E edit ${stamp}\n`);

    step('save');
    await page.getByRole('button', { name: 'Save to worktree' }).click();
    await page.waitForURL(/\/change-requests\/\d+\/files\?path=/);
    const saved = await page.locator('.cm-content').innerText();
    if (!saved.includes(`E2E edit ${stamp}`)) {
        throw new Error('the saved content did not survive the reload');
    }

    step('commit and fire checks');
    await page.fill('input[name="message"]', `E2E commit ${stamp}`);
    await page.getByRole('button', { name: 'Commit & fire checks' }).click();
    await page.waitForURL(/\/builds\/\d+/);
    await page.waitForLoadState('networkidle').catch(() => {});

    step('wait for the firing');
    await page
        .locator('span')
        .filter({ hasText: /^succeeded$/ })
        .first()
        .waitFor({ state: 'visible', timeout: 90_000 });

    step('land the change request');
    await page.goto(`${BASE}/change-requests/${changeRequestId}`);
    await page.getByRole('button', { name: 'Land on the trunk' }).click();
    await page.getByText('landed as').waitFor({ timeout: 30_000 });

    if (pageErrors.length > 0) {
        throw new Error(`browser errors: ${pageErrors.join('; ')}`);
    }

    console.log(`\n✓ core loop passed: ${repositoryUrl} · change request ${changeRequestId}`);
} catch (error) {
    await page.screenshot({ path: 'tests/e2e/failure.png', fullPage: true });
    console.error(`\n✗ ${error.message}`);
    console.error(`   page: ${page.url()}`);
    if (pageErrors.length > 0) {
        console.error(`   browser errors: ${pageErrors.join('; ')}`);
    }
    console.error(`   screenshot: tests/e2e/failure.png`);
    process.exitCode = 1;
} finally {
    await browser.close();
}
