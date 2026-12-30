// Public oracle for the responsive shell at phone width (390x844).
//
// A person signs in on a phone-sized viewport, opens home, presses the menu
// button, tabs through the drawer, and presses Escape. The shell must show a
// top bar with a menu button instead of the fixed sidebar, open the drawer as
// a modal dialog with focus trapped inside, close on Escape or a backdrop
// click and return focus to the menu button, keep main content free of a
// fixed left margin, render
// exactly one main landmark with a skip-to-content link, and never scroll the
// page horizontally. The shell must also show where the person is and what is
// waiting: exactly one nav item marked current (aria-current="page") matching
// the URL on each core route, an unread-notifications count badge on the
// notifications link in the top bar, sidebar and drawer that equals the shared
// unread count and disappears after mark-all-read, and the user name, email
// and sign-out pinned to the bottom of the sidebar and the drawer. Fails
// (RED) while any of that is missing; writes tests/e2e/failure.png with the
// page URL on failure.
//
// The same run also drives the command palette by keyboard: Ctrl-K opens it
// as a modal dialog (aria-modal) with a labelled input and focus inside,
// ArrowDown/ArrowUp move the selection through aria-activedescendant over
// listbox options, Enter routes to the selected destination (new repository,
// the repository's code and history), Tab/Shift+Tab stay trapped inside, and
// Escape closes the dialog and returns focus to the element focused before
// it opened.

// The same run also sweeps every read-only core route at 390px with seeded
// data (a repository, an open change request with a real diff, a fired run,
// a filed issue, an agent session when one exists) and asserts the page
// never scrolls horizontally and nothing is clipped off-screen: the
// document scroll width stays at 390, no element sticks out past the screen
// edge or is cut off by the shell (grids and flex rows must stack or shrink,
// tab rows must wrap), and any code/diff block wider than its box scrolls
// only inside its own container. Every swept document must also render
// exactly one main landmark and one skip-to-content link targeting it.
// Fails (RED) while any route overflows.

import {
    BASE_URL,
    PHONE_VIEWPORT,
    assert,
    formatDiagnostics,
    launchBrowser,
    movePaletteSelectionTo,
    paletteDiagnostics,
    registerAndSignIn,
    routeOverflowDiagnostics,
    shellDiagnostics,
    shellNavDiagnostics,
    step,
    unreadCountProp,
    userBlockAtBottom,
} from './lib.mjs';

const base = BASE_URL;

const browser = await launchBrowser();
const context = await browser.newContext({ viewport: PHONE_VIEWPORT });
const page = await context.newPage();

const pageErrors = [];
page.on('pageerror', (error) => pageErrors.push(error.message));

const activeElementIsSkipLink = () =>
    page.evaluate(() => {
        const el = document.activeElement;
        return !!el && el.tagName === 'A' && el.getAttribute('href') === '#main-content';
    });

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
    const firstTabStopIsSkipLink = await activeElementIsSkipLink();
    assert(firstTabStopIsSkipLink, 'the first focusable element is not the skip-to-content link');

    step('the menu button opens the navigation drawer as a modal dialog and moves focus inside');
    const menuButton = page.getByRole('button', { name: /menu/i }).first();
    await menuButton.click({ timeout: 5_000 });
    const drawer = page.getByRole('dialog');
    await drawer.waitFor({ state: 'visible', timeout: 5_000 });
    assert((await drawer.getAttribute('aria-modal')) === 'true', 'the open drawer is not marked as a modal dialog');
    const focusInsideOnOpen = await page.evaluate(() => {
        const dialog = document.querySelector('[role="dialog"]');
        return !!dialog && dialog.contains(document.activeElement);
    });
    assert(focusInsideOnOpen, 'focus did not move inside the drawer when it opened');

    step('Tab and Shift+Tab keep focus cycling inside the drawer');
    const focusableCount = await page.evaluate(() => {
        const dialog = document.querySelector('[role="dialog"]');
        return dialog
            ? dialog.querySelectorAll('a[href], button, input, select, textarea, [tabindex]:not([tabindex="-1"])')
                  .length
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

    step('clicking the drawer backdrop closes the drawer and focus returns to the menu button');
    await menuButton.click({ timeout: 5_000 });
    await page.getByRole('dialog').waitFor({ state: 'visible', timeout: 5_000 });
    const drawerBackdrop = page.locator('[role="dialog"]').locator('..');
    await drawerBackdrop.click({ position: { x: 300, y: 400 }, timeout: 5_000 });
    await page.waitForTimeout(300);
    const drawerClosedByBackdrop = await page.evaluate(() => !document.querySelector('[role="dialog"]'));
    assert(drawerClosedByBackdrop, 'the drawer is still open after clicking its backdrop');
    const focusReturnedAfterBackdrop = await menuButton.evaluate((el) => el === document.activeElement);
    assert(focusReturnedAfterBackdrop, 'focus did not return to the menu button after the backdrop closed the drawer');

    step('create a repository so a nested route can be checked too');
    await page.goto(`${base}/repositories/new`);
    const repoName = `e2e-shell-${Date.now()}`;
    await page.fill('input[name="name"]', repoName);
    await page.fill('input[name="description"]', 'responsive shell e2e');
    await page.getByRole('button', { name: 'Create repository' }).click();
    await page.waitForURL(/\/repositories\/\d+/);
    const repositoryPath = new URL(page.url()).pathname;

    step(
        'every core route at 390px shows the top bar, one main landmark, the skip link, no fixed margin, no horizontal scroll',
    );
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

    step('Ctrl-K opens the command palette as a modal dialog with a labelled input, and focus moves into the input');
    await page.goto(`${base}/`);
    await page.locator('header a[href="/notifications"]').first().focus();
    await page.keyboard.press('Control+k');
    const palette = page.getByRole('dialog');
    await palette.waitFor({ state: 'visible', timeout: 5_000 });
    let paletteState = await paletteDiagnostics(page);
    console.log(
        `   palette: ${formatDiagnostics({
            open: paletteState.open,
            ariaModal: paletteState.ariaModal,
            inputAriaLabel: paletteState.inputAriaLabel,
            focusIsInput: paletteState.focusIsInput,
            listboxCount: paletteState.listboxCount,
            optionCount: paletteState.optionCount,
            activeDescendant: paletteState.activeDescendant,
        })}`,
    );
    assert(paletteState.open, 'Ctrl-K did not open the command palette as a dialog');
    assert(
        paletteState.ariaModal === 'true',
        'the open command palette is not marked as a modal dialog (aria-modal="true" missing)',
    );
    assert(
        !!paletteState.inputAriaLabel && paletteState.inputAriaLabel.trim() !== '',
        'the palette input carries no aria-label',
    );
    assert(paletteState.focusIsInput, 'focus did not move into the palette input when the dialog opened');

    step('ArrowDown and ArrowUp move the selection through aria-activedescendant over listbox options');
    assert(paletteState.listboxCount === 1, 'the palette destinations are not presented as a single listbox');
    assert(paletteState.optionCount > 0, 'the open palette lists no options');
    assert(
        !!paletteState.activeDescendant &&
            paletteState.selectedOptionRole === 'option' &&
            paletteState.selectedInsideDialog,
        'the palette input does not point aria-activedescendant at an option inside the dialog',
    );
    const firstSelection = paletteState.activeDescendant;
    await page.keyboard.press('ArrowDown');
    paletteState = await paletteDiagnostics(page);
    assert(
        !!paletteState.activeDescendant && paletteState.activeDescendant !== firstSelection,
        'ArrowDown did not move the selection to the next destination',
    );
    await page.keyboard.press('ArrowUp');
    paletteState = await paletteDiagnostics(page);
    assert(
        paletteState.activeDescendant === firstSelection,
        'ArrowUp did not move the selection back to the first destination',
    );

    step('the palette destinations include new repository plus the code and history of the existing repository');
    paletteState = await paletteDiagnostics(page);
    console.log(`   destinations: ${paletteState.optionTexts.join(' | ')}`);
    assert(
        paletteState.optionTexts.some((text) => /create a repository|new repository/i.test(text)),
        'the palette has no new-repository destination',
    );
    assert(
        paletteState.optionTexts.some((text) => /code/i.test(text)),
        'the palette has no code destination for the existing repository',
    );
    assert(
        paletteState.optionTexts.some((text) => /history/i.test(text)),
        'the palette has no history destination for the existing repository',
    );

    step('Enter routes to the selected destination: the repository code browser, chosen by keyboard alone');
    await page.keyboard.type(repoName);
    const codeDestination = await movePaletteSelectionTo(page, /code/i);
    assert(codeDestination, 'no code destination among the options filtered by the repository name');
    await page.keyboard.press('Enter');
    await page.waitForURL((url) => url.pathname === `${repositoryPath}/code`);
    assert(
        new URL(page.url()).pathname === `${repositoryPath}/code`,
        `Enter routed to ${new URL(page.url()).pathname} instead of the repository code browser`,
    );

    step('reopening with Ctrl-K and choosing the history destination routes to the repository history');
    await page.keyboard.press('Control+k');
    await page.getByRole('dialog').waitFor({ state: 'visible', timeout: 5_000 });
    await page.keyboard.type(repoName);
    const historyDestination = await movePaletteSelectionTo(page, /history/i);
    assert(historyDestination, 'no history destination among the options filtered by the repository name');
    await page.keyboard.press('Enter');
    await page.waitForURL((url) => url.pathname === `${repositoryPath}/history`);

    step('the new-repository destination routes to /repositories/new');
    await page.keyboard.press('Control+k');
    await page.getByRole('dialog').waitFor({ state: 'visible', timeout: 5_000 });
    const newRepositoryDestination = await movePaletteSelectionTo(page, /create a repository|new repository/i);
    assert(newRepositoryDestination, 'no new-repository destination in the palette');
    await page.keyboard.press('Enter');
    await page.waitForURL((url) => url.pathname === '/repositories/new');

    step('Tab and Shift+Tab keep focus cycling inside the open palette');
    await page.keyboard.press('Control+k');
    await page.getByRole('dialog').waitFor({ state: 'visible', timeout: 5_000 });
    const paletteFocusable = (await paletteDiagnostics(page)).focusableCount;
    assert(paletteFocusable > 0, 'the open palette has no focusable elements');
    const focusStaysInPalette = async () => (await paletteDiagnostics(page)).focusInside;
    for (let i = 0; i < paletteFocusable + 2; i += 1) {
        await page.keyboard.press('Tab');
        assert(await focusStaysInPalette(), `focus escaped the command palette on Tab press ${i + 1}`);
    }
    await page.keyboard.press('Shift+Tab');
    assert(await focusStaysInPalette(), 'focus escaped the command palette on Shift+Tab');
    await page.keyboard.press('Escape');
    await page.waitForTimeout(300);

    step('Escape closes the palette and focus returns to the element focused before it opened');
    const paletteOpener = page.locator('header a[href="/notifications"]').first();
    await paletteOpener.focus();
    await page.keyboard.press('Control+k');
    await page.getByRole('dialog').waitFor({ state: 'visible', timeout: 5_000 });
    await page.keyboard.press('Escape');
    await page.waitForTimeout(300);
    const paletteClosed = await page.evaluate(() => !document.querySelector('[role="dialog"]'));
    assert(paletteClosed, 'the palette is still open after pressing Escape');
    const paletteFocusReturned = await paletteOpener.evaluate((el) => el === document.activeElement);
    assert(
        paletteFocusReturned,
        'focus did not return to the previously focused element after Escape closed the palette',
    );

    step(
        'a second account is registered; the owner adds them to the repository and changes their role, which leaves two unread notifications for them',
    );
    const teammateContext = await browser.newContext({ viewport: PHONE_VIEWPORT });
    const teammatePage = await teammateContext.newPage();
    const teammate = await registerAndSignIn(teammatePage, base, 'E2E Teammate');

    const membersTab = `${base}${repositoryPath}?tab=members`;
    await page.goto(membersTab);
    await page.fill('input[name="email"]', teammate.email);
    let membership = page.waitForResponse(
        (response) => response.request().method() === 'POST' && response.url().includes('/members'),
    );
    await page.getByRole('button', { name: 'add member' }).click();
    await membership;
    await page.goto(membersTab);
    await page.locator('li').filter({ hasText: teammate.email }).waitFor({ timeout: 10_000 });

    await page.fill('input[name="email"]', teammate.email);
    await page.selectOption('select[name="role"]', 'admin');
    membership = page.waitForResponse(
        (response) => response.request().method() === 'POST' && response.url().includes('/members'),
    );
    await page.getByRole('button', { name: 'add member' }).click();
    await membership;
    await page.goto(membersTab);
    await page.locator('li').filter({ hasText: teammate.email }).waitFor({ timeout: 10_000 });

    const unread = 2;

    step(
        'on every core route the shell badge shows the unread count and exactly the matching nav item is marked current',
    );
    for (const route of ['/', '/search', '/sessions', '/notifications', '/settings']) {
        await teammatePage.goto(`${base}${route}`);
        const nav = await shellNavDiagnostics(teammatePage);
        const prop = await unreadCountProp(teammatePage);
        console.log(
            `   ${route}: shared unread count=${prop} current=${JSON.stringify(nav.currentHrefs)} topBarBadge=${nav.topBar && nav.topBar.badgeLabel} sidebarBadge=${nav.sidebar && nav.sidebar.badgeLabel}`,
        );
        assert(
            prop === unread,
            `${route}: the page does not share an unread-notifications count of ${unread} (got ${prop})`,
        );
        assert(
            nav.currentHrefs.length === 1 && nav.currentHrefs[0] === route,
            `${route}: expected exactly the ${route} nav item marked current, found ${JSON.stringify(nav.currentHrefs)}`,
        );
        assert(
            nav.topBar && nav.topBar.notificationsLink && nav.topBar.badgeLabel === String(unread),
            `${route}: the top bar notifications badge shows ${nav.topBar && nav.topBar.badgeLabel}, expected ${unread}`,
        );
        assert(
            nav.sidebar && nav.sidebar.notificationsLink && nav.sidebar.badgeLabel === String(unread),
            `${route}: the sidebar notifications badge shows ${nav.sidebar && nav.sidebar.badgeLabel}, expected ${unread}`,
        );
    }

    step('on a page outside the five sections no nav item is marked current');
    await teammatePage.goto(`${base}${repositoryPath}`);
    const nestedNav = await shellNavDiagnostics(teammatePage);
    assert(
        nestedNav.currentHrefs.length === 0,
        `${repositoryPath}: expected no nav item marked current, found ${JSON.stringify(nestedNav.currentHrefs)}`,
    );

    step('the open drawer mirrors the current item and the badge, and pins the account block at its bottom');
    await teammatePage.goto(`${base}/search`);
    await teammatePage.getByRole('button', { name: /menu/i }).first().click({ timeout: 5_000 });
    const teammateDrawer = teammatePage.getByRole('dialog');
    await teammateDrawer.waitFor({ state: 'visible', timeout: 5_000 });
    const openNav = await shellNavDiagnostics(teammatePage);
    assert(
        openNav.drawer && openNav.drawer.currentHrefs.length === 1 && openNav.drawer.currentHrefs[0] === '/search',
        `the drawer nav marks ${JSON.stringify(openNav.drawer && openNav.drawer.currentHrefs)}, expected ["/search"]`,
    );
    assert(
        openNav.drawer.badgeLabel === String(unread),
        `the drawer notifications badge shows ${openNav.drawer.badgeLabel}, expected ${unread}`,
    );
    const drawerAccount = await userBlockAtBottom(teammatePage, '[role="dialog"]', teammate.name, teammate.email);
    assert(
        drawerAccount.atBottom && drawerAccount.signOut,
        'the bottom of the drawer does not show the user name, email and sign-out',
    );
    await teammatePage.keyboard.press('Escape');
    await teammatePage.waitForTimeout(300);

    step('the sidebar pins the user name, email and sign-out at its bottom');
    const sidebarAccount = await userBlockAtBottom(teammatePage, 'aside', teammate.name, teammate.email);
    assert(
        sidebarAccount.atBottom && sidebarAccount.signOut,
        'the bottom of the sidebar does not show the user name, email and sign-out',
    );

    step('marking all read from the notifications page clears the badge, and it stays cleared on every route');
    await teammatePage.goto(`${base}/notifications`);
    const readAll = teammatePage.waitForResponse(
        (response) => response.request().method() === 'POST' && response.url().includes('/notifications/read-all'),
    );
    await teammatePage.getByRole('button', { name: /mark all read/i }).click();
    await readAll;
    await teammatePage.waitForTimeout(500);
    const afterReadAll = await shellNavDiagnostics(teammatePage);
    assert(
        afterReadAll.topBar.badgeLabel === null && afterReadAll.sidebar.badgeLabel === null,
        `after read-all the badge is still rendered (top bar ${afterReadAll.topBar.badgeLabel}, sidebar ${afterReadAll.sidebar.badgeLabel})`,
    );
    assert(
        afterReadAll.currentHrefs.length === 1 && afterReadAll.currentHrefs[0] === '/notifications',
        `after read-all the current nav item is ${JSON.stringify(afterReadAll.currentHrefs)}, expected ["/notifications"]`,
    );
    for (const route of ['/', '/search', '/sessions', '/settings', '/notifications']) {
        await teammatePage.goto(`${base}${route}`);
        const nav = await shellNavDiagnostics(teammatePage);
        const prop = await unreadCountProp(teammatePage);
        assert(prop === 0, `${route}: after read-all the page still shares an unread count of ${prop}, expected 0`);
        assert(
            nav.topBar.badgeLabel === null && nav.sidebar.badgeLabel === null,
            `${route}: after read-all the badge still shows (top bar ${nav.topBar.badgeLabel}, sidebar ${nav.sidebar.badgeLabel})`,
        );
        assert(
            nav.currentHrefs.length === 1 && nav.currentHrefs[0] === route,
            `${route}: expected exactly the ${route} nav item marked current, found ${JSON.stringify(nav.currentHrefs)}`,
        );
    }

    await teammateContext.close();

    step(
        'seed a change request with a real diff, a fired run, and a filed issue (seeding at desktop width, then back to phone width)',
    );
    const stamp = Date.now();
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.goto(`${base}${repositoryPath}?tab=changes`);
    await page.fill('input[name="title"]', `E2E responsive change ${stamp}`);
    await page.getByRole('button', { name: 'Open change request' }).click();
    await page.waitForURL(/\/change-requests\/\d+/);
    const changeRequestPath = new URL(page.url()).pathname;

    await page.getByRole('link', { name: 'open the worktree' }).click();
    await page.waitForURL(/\/change-requests\/\d+\/files/);
    await page.getByRole('button', { name: 'README.md' }).click();
    await page.locator('.cm-content').waitFor();
    await page.locator('.cm-content').click();
    await page.keyboard.press('Control+End');
    await page.keyboard.type(`\n\nE2E responsive edit ${stamp}\n`);
    await page.getByRole('button', { name: 'Save to worktree' }).click();
    await page.waitForURL(/\/change-requests\/\d+\/files\?path=/);
    await page.fill('input[name="message"]', `E2E responsive commit ${stamp}`);
    await page.getByRole('button', { name: 'Commit & fire checks' }).click();
    await page.waitForURL(/\/builds\/\d+/);
    const buildPath = new URL(page.url()).pathname;

    await page.goto(`${base}${repositoryPath}?tab=issues`);
    await page.fill('input[name="title"]', `E2E responsive issue ${stamp}`);
    await page.getByRole('button', { name: 'File' }).click();
    await page.waitForURL(/\/issues\/\d+/);
    const issuePath = new URL(page.url()).pathname;

    let agentRunPath = null;
    await page.goto(`${base}${buildPath}`);
    await page.waitForLoadState('domcontentloaded');
    const agentPrompt = page.locator('textarea[name="prompt"]');
    if (await agentPrompt.count()) {
        await agentPrompt.fill(`E2E responsive agent task ${stamp}`);
        await page.getByRole('button', { name: 'Dispatch' }).click();
        await page.waitForURL(/\/agent-runs\/\d+/, { timeout: 8_000 }).catch(() => {});
        if (new URL(page.url()).pathname.startsWith('/agent-runs/')) {
            agentRunPath = new URL(page.url()).pathname;
        }
    }
    if (!agentRunPath) {
        await page.goto(`${base}/sessions`);
        const sessionLink = page.locator('a[href^="/agent-runs/"]').first();
        if (await sessionLink.count()) {
            agentRunPath = new URL(await sessionLink.getAttribute('href'), base).pathname;
        }
    }

    step(
        'at 390px every read-only core route fits the screen: no horizontal page scroll, nothing clipped off-screen, tab rows wrap, code/diff scroll only inside their own container',
    );
    await page.setViewportSize(PHONE_VIEWPORT);
    const coreRoutes = [
        '/',
        repositoryPath,
        `${repositoryPath}/code`,
        `${repositoryPath}/code/README.md`,
        `${repositoryPath}/history`,
        changeRequestPath,
        `${changeRequestPath}/files`,
        `${changeRequestPath}/diff`,
        `${changeRequestPath}/plan`,
        buildPath,
        issuePath,
        '/sessions',
        ...(agentRunPath ? [agentRunPath] : []),
        '/search',
        '/notifications',
        '/settings',
    ];
    const sweep = [];
    for (const route of coreRoutes) {
        await page.goto(`${base}${route}`);
        await page.waitForTimeout(350);
        const landmarks = await shellDiagnostics(page);
        assert(landmarks.mainCount === 1, `${route}: expected exactly one main landmark, found ${landmarks.mainCount}`);
        assert(landmarks.skipLinkCount === 1, `${route}: no skip-to-content link targeting the main landmark`);
        const d = await routeOverflowDiagnostics(page);
        sweep.push({ route, d });
        console.log(
            `   ${route}: docScrollWidth=${d.scrollWidth} exposed=${d.exposedOverflow.length} tabRows=${
                d.tabRows
                    .map((tab) => `${tab.fits ? 'fits' : `overflows ${tab.scrollWidth}>${tab.clientWidth}`}`)
                    .join(',') || 'none'
            } wideCodeBlocks=${d.wideCodeBlocks.length}`,
        );
        for (const offender of d.exposedOverflow.slice(0, 4)) {
            console.log(
                `      clipped: ${offender.element} (right=${offender.right}, needs ${offender.scrollWidth}px in a ${offender.clientWidth}px box)`,
            );
        }
    }
    for (const { route, d } of sweep) {
        assert(
            d.scrollWidth <= 390,
            `${route}: the page scrolls horizontally at 390px (document scroll width ${d.scrollWidth})`,
        );
        assert(
            d.exposedOverflow.length === 0,
            `${route}: ${d.exposedOverflow.length} element(s) stick out past the 390px screen or are cut off by the shell instead of stacking/wrapping — first: ${
                d.exposedOverflow[0] && d.exposedOverflow[0].element
            } (right=${d.exposedOverflow[0] && d.exposedOverflow[0].right}, needs ${d.exposedOverflow[0] && d.exposedOverflow[0].scrollWidth}px in a ${d.exposedOverflow[0] && d.exposedOverflow[0].clientWidth}px box)`,
        );
        for (const tab of d.tabRows) {
            assert(
                tab.fits,
                `${route}: a tab row does not fit 390px and neither wraps nor scrolls inside itself (needs ${tab.scrollWidth}px, has ${tab.clientWidth}px): ${tab.element}`,
            );
        }
        for (const block of d.wideCodeBlocks) {
            assert(
                block.selfScrolling && block.fitsViewport,
                `${route}: a code/diff block is wider than its container but does not scroll inside its own box (needs ${block.scrollWidth}px, has ${block.clientWidth}px, right edge ${block.fitsViewport ? 'fits' : 'past the screen'}): ${block.element}`,
            );
        }
    }

    step('signed out, the sign-in and register pages at 390px also fit with nothing clipped off-screen');
    const anonContext = await browser.newContext({ viewport: PHONE_VIEWPORT });
    const anonPage = await anonContext.newPage();
    for (const route of ['/login', '/register']) {
        await anonPage.goto(`${base}${route}`);
        await anonPage.waitForTimeout(350);
        const d = await routeOverflowDiagnostics(anonPage);
        console.log(`   ${route}: docScrollWidth=${d.scrollWidth} exposed=${d.exposedOverflow.length}`);
        assert(
            d.scrollWidth <= 390,
            `${route}: the page scrolls horizontally at 390px (document scroll width ${d.scrollWidth})`,
        );
        assert(
            d.exposedOverflow.length === 0,
            `${route}: ${d.exposedOverflow.length} element(s) stick out past the 390px screen or are cut off — first: ${
                d.exposedOverflow[0] && d.exposedOverflow[0].element
            }`,
        );
    }
    await anonContext.close();

    if (pageErrors.length > 0) {
        throw new Error(`browser errors: ${pageErrors.join('; ')}`);
    }

    console.log(
        '\n✓ responsive shell at 390px: top bar, drawer with focus handling, one main, skip link, no horizontal scroll',
    );
    console.log(
        '✓ shell navigation at 390px: current nav item per route, unread badge that clears after read-all, account block at the bottom of sidebar and drawer',
    );
    console.log(
        '✓ command palette: Ctrl-K modal dialog with labelled input and focus inside, arrows move aria-activedescendant, Enter routes to new repository/code/history, Tab trapped, Escape closes and returns focus',
    );
    console.log(
        '✓ 390px route sweep: every read-only core route fits the screen with no horizontal page scroll, no clipped content, wrapping tab rows, and code/diff blocks scrolling only inside their own container',
    );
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
