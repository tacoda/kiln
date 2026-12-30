// E2E oracle for the guided rebase-conflict resolution (issue #24): a
// change request whose branch conflicts with a moved base branch rebases,
// stops mid-flight, lists the conflicted file with a per-file resolution
// panel (continue disabled until resolved), resolves by taking one side,
// and continues to a fired check. The raw editor stays as the fallback and
// unsaved edits warn before leaving. User-facing wording only.

import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { BASE_URL, launchBrowser, registerAndSignIn, step } from './lib.mjs';

const BASE = BASE_URL;
const stamp = Date.now();
const repoName = `e2e-rebase-${stamp}`;

const browser = await launchBrowser();
const context = await browser.newContext({ viewport: { width: 1440, height: 900 } });
const page = await context.newPage();

const pageErrors = [];
page.on('pageerror', (error) => pageErrors.push(error.message));

let repoId;
let changeRequestId;

try {
    step('register and create a repository');
    await registerAndSignIn(page, BASE, 'Rebase Conflict');
    await page.keyboard.press('Control+K');
    await page.getByRole('button', { name: /create a repository/ }).click();
    await page.waitForURL(/\/repositories\/new$/);
    await page.fill('input[name="name"]', repoName);
    await page.fill('input[name="description"]', 'rebase conflict e2e');
    await page.getByRole('button', { name: 'Create repository' }).click();
    await page.waitForURL(/\/repositories\/\d+/);
    repoId = page.url().split('/').pop();

    step('mint a git token for the base-branch push');
    await page.goto(`${BASE}/settings`);
    await page.getByRole('button', { name: 'Create token' }).click();
    await page.locator('#git-token code').waitFor({ timeout: 10_000 });
    const gitToken = (await page.locator('#git-token code').innerText()).trim();

    step('push a non-default base branch (direct pushes to the default branch are hook-blocked)');
    const seed = fs.mkdtempSync(path.join(os.tmpdir(), 'kiln-rebase-e2e-'));
    const gitAt = (dir) => (args) => {
        const result = spawnSync('git', args, { cwd: dir, encoding: 'utf8' });
        if (result.status !== 0) {
            throw new Error(`git ${args.join(' ')} failed: ${result.stderr}`);
        }
        return result.stdout;
    };
    const gitSeed = gitAt(seed);
    gitSeed(['clone', `http://kiln:${gitToken}@127.0.0.1:8000/git/${repoId}`, '.']);
    gitSeed(['push', 'origin', 'HEAD:refs/heads/release']);
    fs.rmSync(seed, { recursive: true, force: true });

    step('open a change request based on that branch and commit a README change');
    await page.goto(`${BASE}/repositories/${repoId}?tab=changes`);
    await page.fill('input[name="title"]', `Rebase me ${stamp}`);
    await page.selectOption('select[name="base_branch"]', 'release');
    await page.getByRole('button', { name: 'Open change request' }).click();
    await page.waitForURL(/\/change-requests\/\d+/);
    changeRequestId = page.url().split('/').pop();
    await page.getByRole('link', { name: 'open the worktree' }).click();
    await page.waitForURL(/\/change-requests\/\d+\/files/);
    await page.getByRole('button', { name: 'README.md', exact: true }).click();
    await page.locator('.cm-content').waitFor();
    await page.locator('.cm-content').click();
    await page.keyboard.press('Control+End');
    await page.keyboard.type(`\n\nchange side ${stamp}\n`);
    await page.getByText('unsaved', { exact: true }).waitFor({ timeout: 10_000 });
    await page.getByRole('button', { name: 'Save to worktree' }).click();
    await page.waitForFunction(() => !document.body.innerText.includes('unsaved'), { timeout: 10_000 });
    await page.fill('input[name="message"]', 'change the readme');
    await page.getByRole('button', { name: /Commit & fire checks/ }).click();
    await page.waitForURL(/\/builds\/\d+/);

    step('move the base branch with a conflicting commit over git smart HTTP');
    const work = fs.mkdtempSync(path.join(os.tmpdir(), 'kiln-rebase-e2e-'));
    const git = gitAt(work);
    git(['clone', `http://kiln:${gitToken}@127.0.0.1:8000/git/${repoId}`, '.']);
    git(['checkout', 'release']);
    fs.writeFileSync(path.join(work, 'README.md'), `base moved ${stamp}\n`);
    git(['add', '-A']);
    git(['-c', 'user.email=e2e@kiln.test', '-c', 'user.name=E2E', 'commit', '-m', 'base moves']);
    git(['push', 'origin', 'HEAD:release']);
    fs.rmSync(work, { recursive: true, force: true });

    step('rebase from the change request page; it stops on the conflict');
    await page.goto(`${BASE}/change-requests/${changeRequestId}`);
    await page.getByText('Rebase', { exact: true }).waitFor({ timeout: 10_000 });
    await page.getByRole('button', { name: 'Rebase', exact: true }).click();
    await page.waitForURL(/\/change-requests\/\d+\/files/);
    await page.getByText('rebase in progress').waitFor({ timeout: 10_000 });

    step('the conflicted file is listed and continue is disabled with the count');
    const continueButton = page.getByRole('button', { name: /Continue rebase/ });
    await continueButton.waitFor({ timeout: 10_000 });
    if (!(await continueButton.isDisabled())) {
        throw new Error('continue is enabled while a conflict remains');
    }
    if (!(await continueButton.innerText()).includes('1 left')) {
        throw new Error('the remaining conflict count is not shown on the button');
    }
    await page.getByRole('button', { name: 'resolve the conflict in README.md' }).waitFor({ timeout: 10_000 });

    step('the raw editor still opens the conflicted file with its markers');
    await page.getByRole('button', { name: 'README.md', exact: true }).click();
    await page.locator('.cm-content').waitFor();
    const raw = await page.locator('.cm-content').innerText();
    if (!raw.includes('<<<<<<<')) {
        throw new Error('the raw editor does not show the conflict markers');
    }

    step('navigating away with unsaved edits asks first');
    await page.locator('.cm-content').click();
    await page.keyboard.press('Control+End');
    await page.keyboard.type(`\n\nunsaved ${stamp}\n`);
    await page.getByText('unsaved', { exact: true }).waitFor({ timeout: 10_000 });
    await page.getByRole('link', { name: /← #\d+/ }).click();
    const leaveDialog = page.getByRole('alertdialog');
    await leaveDialog.waitFor({ timeout: 10_000 });
    if (!(await leaveDialog.innerText()).includes('Leave the worktree?')) {
        throw new Error('the leave dialog does not warn about unsaved changes');
    }
    await leaveDialog.getByRole('button', { name: 'keep editing' }).click();
    await page.waitForURL(/\/change-requests\/\d+\/files/);

    step('resolve the conflict by taking the incoming side');
    await page.getByRole('button', { name: 'resolve the conflict in README.md' }).click();
    await page.getByText('resolve README.md').waitFor({ timeout: 10_000 });
    await page.getByText('current (ours)', { exact: true }).waitFor({ timeout: 10_000 });
    await page.getByText('incoming (theirs)', { exact: true }).waitFor({ timeout: 10_000 });
    await page.getByRole('button', { name: 'accept incoming (theirs)' }).click();
    await page.waitForFunction(
        () => {
            const button = [...document.querySelectorAll('button')].find((b) =>
                b.innerText.includes('Continue rebase'),
            );
            return button && !button.disabled;
        },
        { timeout: 10_000 },
    );

    step('continue finishes the rebase and fires checks on the new tip');
    await page.getByRole('button', { name: 'Continue rebase' }).click();
    await page.waitForURL(/\/builds\/\d+/);

    if (pageErrors.length > 0) {
        throw new Error(`browser errors: ${pageErrors.join('; ')}`);
    }

    console.log(`\n✓ rebase conflict passed: repository ${repoId} · change request ${changeRequestId}`);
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
