// Public oracle for the responsive shell at phone width (390x844).
//
// A person signs in on a phone-sized viewport, opens home, presses the menu
// button, tabs through the drawer, and presses Escape. The shell must show a
// top bar with a menu button instead of the fixed sidebar, open the drawer as
// a modal dialog with focus trapped inside, close on Escape and return focus to
// the menu button, keep main content free of a fixed left margin, render
// exactly one main landmark with a skip-to-content link, and never scroll the
// page horizontally. Fails (RED) while any of that is missing; writes
// tests/e2e/failure.png with the page URL on failure.

import {
    BASE_URL,
    PHONE_VIEWPORT,
    assert,
    formatDiagnostics,
    launchBrowser,
    registerAndSignIn,
    shellDiagnostics,
    step,
} from './lib.mjs';

const base = BASE_URL;

const browser = await launchBrowser();
const context = await browser.newContext({ viewport: PHONE_VIEWPORT });
const page = await context.newPage();

const pageErrors = [];
page.on('pageerror', (error) => pageErrors.push(error.message));

const activeElementIs = (predicateSource) =>
    page.evaluate(new Function(`return (${predicateSource})(document.activeElement)`));

try {
    step('phone width, signed out: the sign-in and register pages render one main landmark and fit 390px');
    for (const route of ['/login', '/register']) {
        await page.goto(`${base}${route}`);
        const d = await shellDiagnostics(page);
        console.log(`   ${route}: ${formatDiagnostics(d)}`);
        assert(d.mainCount === 1, `${route}: expected exactly one main landmark, found ${d.mainCount}`);
        assert(d.scrollWidth <= 390, `${route}: page overflows horizontally at 390px (scrollWidth ${d.scrollWidth})`);
    }

    step('sign up on a phone-sized viewport and land on home');
    await registerAndSignIn(page, base);
    const home = await shellDiagnostics(page);
    console.log(`   /: ${formatDiagnostics(home)}`);

    step('at 390px the shell shows a top bar with a menu button instead of the fixed sidebar');
    assert(home.topBarVisible, 'at 390px no top bar is shown; the fixed sidebar is still rendered');
    assert(home.menuButtonCount >= 1, 'at 390px no menu button is shown in the top bar');
    assert(!home.sidebarVisible, 'at 390px the fixed sidebar is still visible');

    step('main content has no fixed left margin and the page does not scroll horizontally');
    assert(
        home.mainMarginLeft === '0px',
        `at 390px main content still carries a fixed left margin of ${home.mainMarginLeft}`,
    );
    assert(home.scrollWidth <= 390, `at 390px the page scrolls horizontally (scrollWidth ${home.scrollWidth})`);

    step('the document has exactly one main landmark and a skip-to-content link targeting it');
    assert(home.mainCount === 1, `expected exactly one main landmark, found ${home.mainCount}`);
    assert(home.mainHasContentId, 'the main landmark does not carry the skip-link target id');
    assert(home.skipLinkCount === 1, 'no skip-to-content link targeting the main landmark is present');
    await page.evaluate(() => document.activeElement && document.activeElement.blur());
    await page.keyboard.press('Tab');
    const firstTabStopIsSkipLink = await activeElementIs(
        '(el) => !!el && el.tagName === "A" && el.getAttribute("href") === "#main-content"',
    );
    assert(firstTabStopIsSkipLink, 'the first focusable element is not the skip-to-content link');

    step('the menu button opens the navigation drawer as a modal dialog and moves focus inside');
    const menuButton = page.getByRole('button', { name: /menu/i }).first();
    await menuButton.click({ timeout: 5_000 });
    const drawer = page.getByRole('dialog');
    await drawer.waitFor({ state: 'visible', timeout: 5_000 });
    assert(
        (await drawer.getAttribute('aria-modal')) === 'true',
        'the open drawer is not marked as a modal dialog',
    );
    const focusInsideOnOpen = await page.evaluate(() => {
        const dialog = document.querySelector('[role="dialog"]');
        return !!dialog && dialog.contains(document.activeElement);
    });
    assert(focusInsideOnOpen, 'focus did not move inside the drawer when it opened');

    step('Tab and Shift+Tab keep focus cycling inside the drawer');
    const focusableCount = await page.evaluate(() => {
        const dialog = document.querySelector('[role="dialog"]');
        return dialog
            ? dialog.querySelectorAll('a[href], button, input, select, textarea, [tabindex]:not([tabindex="-1"])').length
            : 0;
    });
    assert(focusableCount > 0, 'the open drawer has no focusable elements');
    const focusStaysInside = async () =>
        page.evaluate(() => {
            const dialog = document.querySelector('[role="dialog"]');
            return !!dialog && dialog.contains(document.activeElement);
        });
    for (let i = 0; i < focusableCount + 2; i += 1) {
        await page.keyboard.press('Tab');
        assert(await focusStaysInside(), `focus escaped the drawer on Tab press ${i + 1}`);
    }
    await page.keyboard.press('Shift+Tab');
    assert(await focusStaysInside(), 'focus escaped the drawer on Shift+Tab');

    step('Escape closes the drawer and focus returns to the menu button');
    await page.keyboard.press('Escape');
    await page.waitForTimeout(300);
    const drawerStillOpen = await page.evaluate(() => {
        const dialog = document.querySelector('[role="dialog"]');
        return !!dialog && dialog.getBoundingClientRect().width > 0;
    });
    assert(!drawerStillOpen, 'the drawer is still open after pressing Escape');
    const focusReturned = await menuButton.evaluate((el) => el === document.activeElement);
    assert(focusReturned, 'focus did not return to the menu button after Escape closed the drawer');

    step('create a repository so a nested route can be checked too');
    await page.goto(`${base}/repositories/new`);
    const repoName = `e2e-shell-${Date.now()}`;
    await page.fill('input[name="name"]', repoName);
    await page.fill('input[name="description"]', 'responsive shell e2e');
    await page.getByRole('button', { name: 'Create repository' }).click();
    await page.waitForURL(/\/repositories\/\d+/);
    const repositoryPath = new URL(page.url()).pathname;

    step('every core route at 390px shows the top bar, one main landmark, the skip link, no fixed margin, no horizontal scroll');
    for (const route of ['/', '/search', '/sessions', '/notifications', '/settings', repositoryPath]) {
        await page.goto(`${base}${route}`);
        const d = await shellDiagnostics(page);
        console.log(`   ${route}: ${formatDiagnostics(d)}`);
        assert(d.topBarVisible, `${route}: at 390px no top bar is shown`);
        assert(d.menuButtonCount >= 1, `${route}: at 390px no menu button is shown`);
        assert(!d.sidebarVisible, `${route}: at 390px the fixed sidebar is still visible`);
        assert(d.mainCount === 1, `${route}: expected exactly one main landmark, found ${d.mainCount}`);
        assert(d.skipLinkCount === 1, `${route}: no skip-to-content link targeting the main landmark`);
        assert(d.mainMarginLeft === '0px', `${route}: main content keeps a fixed left margin of ${d.mainMarginLeft}`);
        assert(d.scrollWidth <= 390, `${route}: page scrolls horizontally at 390px (scrollWidth ${d.scrollWidth})`);
    }

    if (pageErrors.length > 0) {
        throw new Error(`browser errors: ${pageErrors.join('; ')}`);
    }

    console.log('\n✓ responsive shell at 390px: top bar, drawer with focus handling, one main, skip link, no horizontal scroll');
} catch (error) {
    await page.screenshot({ path: 'tests/e2e/failure.png', fullPage: true }).catch(() => {});
    console.error(`\n✗ ${error.message}`);
    console.error(`   page: ${page.url()}`);
    if (pageErrors.length > 0) {
        console.error(`   browser errors: ${pageErrors.join('; ')}`);
    }
    console.error('   screenshot: tests/e2e/failure.png');
    process.exitCode = 1;
} finally {
    await browser.close();
}
