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

    step('open the new repository page from the command palette');
    await page.keyboard.press('Control+K');
    await page.getByRole('button', { name: /create a repository/ }).click();
    await page.waitForURL(/\/repositories\/new$/);

    step('create a repository from the new page, without build commands');
    if ((await page.locator('[name="commands"]').count()) > 0) {
        throw new Error('the new repository page still offers the legacy commands field');
    }
    const starterCi = page.locator('input[name="starter_ci"]');
    if ((await starterCi.count()) === 0 || !(await starterCi.isChecked())) {
        throw new Error('the starter CI workflow checkbox is missing or not on by default');
    }
    if ((await page.locator('input[name="import_url"]').count()) === 0) {
        throw new Error('the new repository page has no import section');
    }
    await page.fill('input[name="name"]', repoName);
    await page.fill('input[name="description"]', 'core loop e2e');
    await page.getByRole('button', { name: 'Create repository' }).click();
    await page.waitForURL(/\/repositories\/\d+/);

    const repositoryUrl = page.url();

    step('repository tabs are URL-backed and survive reload');
    await page.getByRole('tab', { name: 'Runs' }).click();
    await page.waitForURL(/\/repositories\/\d+\?tab=runs/);
    await page.reload();
    await page.waitForURL(/\/repositories\/\d+\?tab=runs/);
    if (!page.url().includes('tab=runs')) throw new Error('the runs tab did not survive reload');
    await page.getByRole('tab', { name: 'Changes' }).click();
    await page.waitForURL(/\/repositories\/\d+(\?|$)/);

    step('browse the repository code in the browser');
    await page.getByRole('tab', { name: 'Code' }).click();
    await page.waitForURL(/\/repositories\/\d+\?tab=code/);
    await page.getByRole('link', { name: 'README.md' }).click();
    await page.waitForURL(/\/repositories\/\d+\/code\/README\.md/);
    await page.getByText(`# ${repoName}`).waitFor({ timeout: 10_000 });

    step('browse commits and a commit diff');
    await page.goto(`${repositoryUrl}?tab=code`);
    await page.getByRole('link', { name: /main · commits/ }).click();
    await page.waitForURL(/\/repositories\/\d+\/commits\/main/);
    await page.locator('a[href*="/commit/"]').first().click();
    await page.waitForURL(/\/repositories\/\d+\/commit\/[0-9a-f]{40}/);
    await page.getByText('diff against').waitFor({ timeout: 10_000 });
    await page.getByText('README.md').first().waitFor({ timeout: 10_000 });
    await page.goto(`${repositoryUrl}?tab=changes`);
    await page.waitForURL(/\/repositories\/\d+(\?|$)/);

    step('open a change request');
    await page.fill('input[name="title"]', `E2E change ${stamp}`);
    await page.getByRole('button', { name: 'Open change request' }).click();
    await page.waitForURL(/\/change-requests\/\d+/);
    const changeRequestUrl = page.url();
    const changeRequestId = changeRequestUrl.split('/').pop();

    step('a refused dispatch stays on the page with an inline message and keeps the input');
    await page.fill('textarea[name="prompt"]', 'E2E dispatch');
    await page.getByRole('button', { name: 'Hand off to an agent' }).click();
    await page.getByRole('alert').filter({ hasText: 'no LLM provider connected' }).waitFor({ timeout: 10_000 });
    if (!page.url().startsWith(`${BASE}/change-requests/${changeRequestId}`)) {
        throw new Error('the refused dispatch navigated away from the change request page');
    }
    if (!(await page.locator('textarea[name="prompt"]').inputValue()).includes('E2E dispatch')) {
        throw new Error('the entered prompt was lost when the dispatch was refused');
    }

    step('close asks through the confirm dialog, and Escape cancels it');
    await page.getByRole('button', { name: 'Close', exact: true }).click();
    const closeDialog = page.getByRole('alertdialog');
    await closeDialog.waitFor({ timeout: 10_000 });
    await page.keyboard.press('Escape');
    if ((await closeDialog.count()) !== 0) throw new Error('Escape did not close the confirm dialog');
    if (!page.url().startsWith(`${BASE}/change-requests/${changeRequestId}`)) {
        throw new Error('cancelling the close navigated away');
    }

    step('change request primary tabs are URL-backed');
    await page.getByRole('tab', { name: 'Runs' }).click();
    await page.waitForURL(/\/change-requests\/\d+\?tab=runs/);
    await page.reload();
    if (!page.url().includes('tab=runs')) throw new Error('the runs tab did not survive reload');
    // Browser-first copy: no push-first guidance on the empty runs surface.
    await page.getByText('No runs yet — commit in the worktree to fire checks.').waitFor({ timeout: 10_000 });
    if ((await page.getByText('push to').count()) > 0) throw new Error('push-first copy is still shown');
    await page.getByRole('tab', { name: 'Diff' }).click();
    await page.waitForURL(/\/change-requests\/\d+\/diff/);
    await page.getByRole('tab', { name: 'Impact' }).click();
    await page.waitForURL(/\/change-requests\/\d+\/plan/);
    await page.getByRole('tab', { name: 'Files' }).click();
    await page.waitForURL(/\/change-requests\/\d+\/files/);
    await page.getByRole('tab', { name: 'Overview' }).click();
    await page.waitForURL(/\/change-requests\/\d+(\?|$)/);

    step('open the worktree');
    await page.getByRole('link', { name: 'open the worktree' }).click();
    await page.waitForURL(/\/change-requests\/\d+\/files/);

    step('select README.md and edit it');
    await page.getByRole('button', { name: 'README.md' }).click();
    await page.locator('.cm-content').waitFor();
    await page.locator('.cm-content').click();
    await page.keyboard.press('Control+End');
    await page.keyboard.type(`\n\nE2E edit ${stamp}\n`);
    await page.getByText('unsaved').waitFor({ timeout: 10_000 });

    step('switching files while dirty asks first');
    await page.getByRole('button', { name: /ci\.toml/ }).click();
    const switchDialog = page.getByRole('alertdialog');
    await switchDialog.waitFor({ timeout: 10_000 });
    if (!(await switchDialog.innerText()).includes('unsaved')) {
        throw new Error('the switch dialog did not name the unsaved changes');
    }
    await page.getByRole('button', { name: 'keep editing' }).click();
    if ((await switchDialog.count()) !== 0) throw new Error('the switch dialog did not close on cancel');
    if (!page.url().includes('/files')) throw new Error('cancelling the switch navigated away');

    step('leaving the tab while dirty asks first');
    await page.getByRole('tab', { name: 'Overview' }).click();
    const leaveDialog = page.getByRole('alertdialog');
    await leaveDialog.waitFor({ timeout: 10_000 });
    await page.getByRole('button', { name: 'keep editing' }).click();
    if ((await leaveDialog.count()) !== 0) throw new Error('the leave dialog did not close on cancel');
    if (!page.url().includes('/files')) throw new Error('cancelling the tab switch navigated away');

    step('save');
    await page.getByRole('button', { name: 'Save to worktree' }).click();
    await page.waitForURL(/\/change-requests\/\d+\/files\?path=/);
    const saved = await page.locator('.cm-content').innerText();
    if (!saved.includes(`E2E edit ${stamp}`)) {
        throw new Error('the saved content did not survive the reload');
    }
    if ((await page.getByText('unsaved').count()) > 0) {
        throw new Error('the unsaved indicator did not clear after a successful save');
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
    await page.getByRole('button', { name: 'Land on main' }).click();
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
