// E2E oracle for slice S6 (promise P6): the shared-worktree conflict UI.
// Two browser tabs edit the same worktree file; the second save is refused
// inline with a recovery path, presence and last-writer info show on the
// page. User-facing wording only; no production symbols.

import { BASE_URL, launchBrowser, registerAndSignIn, step } from './lib.mjs';

const BASE = BASE_URL;
const stamp = Date.now();
const repoName = `e2e-conflict-${stamp}`;

const browser = await launchBrowser();
const context = await browser.newContext({ viewport: { width: 1440, height: 900 } });
const page = await context.newPage();

const pageErrors = [];
page.on('pageerror', (error) => pageErrors.push(error.message));

async function openWorktree(target) {
    await target.goto(`${BASE}/repositories/${repoId}?tab=changes`);
    await target.fill('input[name="title"]', `Conflict e2e ${stamp}`);
    await target.getByRole('button', { name: 'Open change request' }).click();
    await target.waitForURL(/\/change-requests\/\d+/);
    const changeRequestId = target.url().split('/').pop();
    await target.getByRole('link', { name: 'open the worktree' }).click();
    await target.waitForURL(/\/change-requests\/\d+\/files/);
    return changeRequestId;
}

async function editReadme(target, text) {
    await target.getByRole('button', { name: 'README.md' }).click();
    await target.locator('.cm-content').waitFor();
    await target.locator('.cm-content').click();
    await target.keyboard.press('Control+End');
    await target.keyboard.type(text);
    await target.getByText('unsaved').waitFor({ timeout: 10_000 });
}

let repoId;

try {
    step('register and create a repository');
    await registerAndSignIn(page, BASE, 'E2E Conflict');
    await page.keyboard.press('Control+K');
    await page.getByRole('button', { name: /create a repository/ }).click();
    await page.waitForURL(/\/repositories\/new$/);
    await page.fill('input[name="name"]', repoName);
    await page.fill('input[name="description"]', 'conflict ui e2e');
    await page.getByRole('button', { name: 'Create repository' }).click();
    await page.waitForURL(/\/repositories\/\d+/);
    repoId = page.url().split('/').pop();

    step('open a change request and its worktree in a second tab');
    const changeRequestId = await openWorktree(page);
    const other = await context.newPage();
    other.on('pageerror', (error) => pageErrors.push(`tab2: ${error.message}`));
    await other.goto(`${BASE}/change-requests/${changeRequestId}/files`);

    step('both tabs edit the same file');
    await editReadme(page, `\n\nfirst editor ${stamp}\n`);
    await editReadme(other, `\n\nsecond editor ${stamp}\n`);

    step('presence and last-writer info show on the page');
    await page.getByText('viewing:').waitFor({ timeout: 10_000 });
    if (!(await page.getByText('E2E Conflict (you)').count())) {
        throw new Error('the presence list does not name the current viewer');
    }

    step('the first tab saves');
    await page.getByRole('button', { name: 'Save to worktree' }).click();
    await page.waitForURL(/\/change-requests\/\d+\/files\?path=/);
    if ((await page.getByText('unsaved').count()) > 0) {
        throw new Error('the first save did not clear the unsaved indicator');
    }
    await page.getByText(`last edited by E2E Conflict`).waitFor({ timeout: 10_000 });

    step('the second tab\'s stale save is refused inline with a recovery path');
    await other.getByRole('button', { name: 'Save to worktree' }).click();
    const alert = other.getByRole('alert');
    await alert.waitFor({ timeout: 10_000 });
    if (!(await alert.innerText()).includes('changed on disk')) {
        throw new Error('the conflict alert does not say the file changed on disk');
    }
    await other.getByRole('button', { name: 'Reload latest' }).waitFor({ timeout: 10_000 });
    await other.getByRole('button', { name: 'Overwrite with my version' }).waitFor({ timeout: 10_000 });
    if ((await other.getByText('unsaved').count()) === 0) {
        throw new Error('the dirty buffer did not survive the refusal');
    }
    const staleButton = other.getByRole('button', { name: /README\.md/ });
    if (!(await staleButton.getAttribute('aria-label')).includes('changed on disk')) {
        throw new Error('the file tree does not highlight the stale file');
    }

    step('overwrite with my version is an explicit second confirmation');
    await other.getByRole('button', { name: 'Overwrite with my version', exact: true }).click();
    const overwriteDialog = other.getByRole('alertdialog');
    await overwriteDialog.waitFor({ timeout: 10_000 });
    await overwriteDialog.getByRole('button', { name: 'overwrite with my version', exact: true }).click();
    await other.waitForFunction(() => !document.body.innerText.includes('unsaved'), { timeout: 10_000 });
    await other
        .locator('.cm-content')
        .filter({ hasText: `second editor ${stamp}` })
        .waitFor({ timeout: 10_000 });
    const afterOverwrite = await other.locator('.cm-content').innerText();
    if (!afterOverwrite.includes(`second editor ${stamp}`)) {
        throw new Error('the overwrite did not land the second editor\'s content');
    }

    step('a second conflict can reload latest instead');
    await editReadme(other, `\n\nsecond editor again ${stamp}\n`);
    await other.getByRole('button', { name: 'Save to worktree' }).click();
    await other.waitForFunction(() => !document.body.innerText.includes('unsaved'), { timeout: 10_000 });

    // The first tab's version is now stale: its save is refused inline.
    await editReadme(page, `\n\nfirst editor stale ${stamp}\n`);
    await page.getByRole('button', { name: 'Save to worktree' }).click();
    await page.getByRole('alert').waitFor({ timeout: 10_000 });
    await page.getByRole('button', { name: 'Reload latest', exact: true }).click();
    await page.waitForFunction(() => !document.body.innerText.includes('unsaved'), { timeout: 10_000 });
    await page
        .locator('.cm-content')
        .filter({ hasText: `second editor again ${stamp}` })
        .waitFor({ timeout: 10_000 });
    const afterReload = await page.locator('.cm-content').innerText();
    if (!afterReload.includes(`second editor again ${stamp}`)) {
        throw new Error('reload latest did not load the other editor\'s content');
    }

    if (pageErrors.length > 0) {
        throw new Error(`browser errors: ${pageErrors.join('; ')}`);
    }

    console.log(`\n✓ conflict ui passed: repository ${repoId} · change request ${changeRequestId}`);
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
