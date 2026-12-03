// Run against a local Dioxus server; optional paths reuse an existing Playwright installation.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const { chromium } = require(process.env.PLAYWRIGHT_MODULE || 'playwright');

async function waitForProteinFrame(page, canvas) {
  const deadline = Date.now() + 10000;
  // The canvas can become visible before WebGL presents the first frame.
  do {
    const frame = await canvas.screenshot();
    const hasProtein = await page.evaluate(async base64 => {
      const image = await createImageBitmap(await (await fetch(`data:image/png;base64,${base64}`)).blob());
      const context = new OffscreenCanvas(image.width, image.height).getContext('2d');
      context.drawImage(image, 0, 0);
      const { data } = context.getImageData(0, 0, image.width, image.height);
      image.close();
      let brightPixels = 0;
      for (let i = 0; i < data.length; i += 4) {
        if (Math.max(data[i], data[i + 1], data[i + 2]) > 110 && ++brightPixels >= 1000) return true;
      }
      return false;
    }, frame.toString('base64'));
    if (hasProtein) return frame;
  } while (Date.now() < deadline);
  assert.fail('The homepage canvas did not present a protein frame');
}

(async () => {
  const directory = process.env.SCREENSHOT_DIR || 'target/home-review';
  fs.mkdirSync(directory, { recursive: true });
  const browser = await chromium.launch({
    headless: true,
    ...(process.env.CHROMIUM_PATH ? { executablePath: process.env.CHROMIUM_PATH } : {}),
  });
  try {
    const page = await browser.newPage();
    page.setDefaultTimeout(120000);
    const errors = [];
    page.on('pageerror', error => errors.push(error.message));
    await page.emulateMedia({ reducedMotion: 'reduce' });
    await page.goto(process.env.TEST_BASE_URL || 'http://127.0.0.1:8091/');
    await page.locator('#home-title').waitFor();
    assert.equal(await page.locator('h1').count(), 1);
    assert.equal(await page.locator('h1').innerText(), 'COSMol Studio');
    assert((await page.title()).startsWith('COSMol Studio'));
    for (const name of ['Featured Applications', 'Explore What You Can Do', 'Why COSMol Studio', 'Build With the Ecosystem', 'Help Shape COSMol Studio']) {
      assert.equal(await page.getByRole('heading', { name, exact: true }).count(), 1);
    }
    const canvas = page.locator('#home-protein-canvas');
    await canvas.waitFor({ state: 'visible' });
    assert.match(await canvas.getAttribute('aria-label'), /green fluorescent protein with a flat-lit teal ribbon, dark outlines/);
    const preview = canvas.locator('xpath=../..');
    assert.equal(await preview.locator('button, a, figcaption').count(), 0);
    assert.equal(await page.getByText('For developers', { exact: true }).count(), 0);
    const before = await waitForProteinFrame(page, canvas);
    await page.waitForTimeout(250);
    assert(before.equals(await canvas.screenshot()), 'Reduced motion must keep the protein still');
    const box = await canvas.boundingBox();
    await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
    await page.mouse.down();
    await page.mouse.move(box.x + box.width / 2 + 110, box.y + box.height / 2 + 22, { steps: 8 });
    await page.mouse.up();
    await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
    assert(!before.equals(await canvas.screenshot()), 'Dragging must rotate the real protein');
    assert.equal(await preview.locator('img[src*="concept"]').count(), 0);
    const featured = page.locator('#featured-applications');
    assert.deepEqual(await featured.getByRole('heading', { level: 3 }).allTextContents(), [
      'Molecular Viewer', 'Molecular Utilities', 'Protein-Ligand Interactions',
    ]);
    const viewerImageAlt = 'Hemoglobin ribbons rendered with flat lighting in COSMol Viewer';
    const viewerImage = featured.getByAltText(viewerImageAlt);
    assert.match(await viewerImage.getAttribute('src'), /hemoglobin-viewer/);
    const interactionCard = featured.getByRole('article').filter({ hasText: 'Protein-Ligand Interactions' });
    assert.equal(await interactionCard.getByText('Coming soon', { exact: true }).count(), 1);
    for (const image of await featured.locator('img').all()) {
      await image.scrollIntoViewIfNeeded();
      await image.evaluate(element => element.decode());
    }
    const layoutIssues = [];
    for (const [name, width, height] of [
      ['desktop', 1440, 900], ['wide', 1920, 1080], ['tablet', 1024, 768],
      ['mobile', 390, 844], ['small', 375, 667], ['narrow', 320, 640],
    ]) {
      await page.setViewportSize({ width, height });
      await page.evaluate(() => scrollTo(0, 0));
      await page.waitForTimeout(150);
      const geometry = await page.evaluate(() => ({
        width: document.documentElement.scrollWidth,
        viewport: innerWidth,
        nextSection: document.querySelector('#featured-applications').getBoundingClientRect().top,
        overflow: [...document.querySelectorAll('#home-page h1, #home-page h2, #home-page h3, #home-page p, #home-page button, header nav a, header nav button')]
          .filter(element => element.getBoundingClientRect().width && getComputedStyle(element).visibility !== 'hidden' && element.scrollWidth > element.clientWidth + 2)
          .map(element => element.textContent.trim()),
      }));
      if (geometry.width > width || geometry.nextSection >= height + 32 || geometry.overflow.length) {
        layoutIssues.push({ name, ...geometry });
      }
      await page.screenshot({ path: `${directory}/home-${name}.png` });
      if (name === 'desktop' || name === 'mobile') {
        await page.screenshot({ path: `${directory}/home-${name}-full.png`, fullPage: true });
      }
      console.log(name, geometry);
    }

    await page.setViewportSize({ width: 1440, height: 900 });
    const readHomeLayout = () => page.locator('#home-page').evaluate(home => {
      const footer = document.querySelector('#main > footer');
      const bounds = home.getBoundingClientRect();
      return {
        top: bounds.top + window.scrollY,
        footerFollowsHome: Boolean(footer && footer.getBoundingClientRect().top >= bounds.bottom),
      };
    });
    const expectedLayout = { top: 0, footerFollowsHome: true };
    assert.deepEqual(await readHomeLayout(), expectedLayout);
    for (const returnHome of [
      () => page.locator('header nav a[href="/"]').click(),
      () => page.goBack(),
    ]) {
      await page.locator('#capabilities a[href="/smiles-to-svg"]').click();
      await page.locator('#svg-output img').waitFor();
      await returnHome();
      await canvas.waitFor({ state: 'visible' });
      assert.deepEqual(await readHomeLayout(), expectedLayout, 'Returning from SMILES to SVG must keep the footer below the homepage');
    }

    const opener = page.locator('#featured-applications').getByRole('button', { name: 'Preview Protein-Ligand Interactions', exact: true });
    await opener.click();
    const dialog = page.locator('#home-preview-dialog');
    await dialog.waitFor({ state: 'visible' });
    assert(await dialog.evaluate(element => element.matches(':modal')));
    assert(await dialog.getByRole('button', { name: 'Close preview' }).evaluate(element => document.activeElement === element));
    await page.keyboard.press('Tab');
    assert(await page.evaluate(() => !!document.activeElement.closest('#home-preview-dialog')));
    await page.screenshot({ path: `${directory}/home-preview.png` });
    await page.keyboard.press('Escape');
    await dialog.waitFor({ state: 'detached' });
    assert(await opener.evaluate(element => document.activeElement === element), 'Focus must return to the preview trigger');
    await opener.click();
    await dialog.getByRole('button', { name: 'Close preview' }).click();
    await dialog.waitFor({ state: 'detached' });
    await opener.click();
    await page.mouse.click(5, 5);
    await dialog.waitFor({ state: 'detached' });

    await page.locator('#featured-applications').getByRole('button', { name: 'Preview Molecular Viewer', exact: true }).click();
    await dialog.waitFor({ state: 'visible' });
    assert.equal(await dialog.getByAltText(viewerImageAlt).getAttribute('src'), await viewerImage.getAttribute('src'));
    await page.setViewportSize({ width: 390, height: 844 });
    assert(await dialog.evaluate(element => element.getBoundingClientRect().width <= innerWidth));
    await page.screenshot({ path: `${directory}/home-preview-mobile.png` });
    await dialog.getByRole('link', { name: 'Open Protein Viewer', exact: true }).click();
    await page.getByRole('heading', { name: 'Protein Structure Viewer' }).waitFor();
    await dialog.waitFor({ state: 'detached' });
    await page.goBack();
    await page.locator('#home-title').waitFor();

    await page.getByRole('link', { name: 'Explore examples', exact: true }).click();
    assert.equal(new URL(page.url()).hash, '#featured-applications');
    const anchorTop = await page.locator('#featured-applications').evaluate(element => element.getBoundingClientRect().top);
    assert(anchorTop >= 80 && anchorTop <= 110, `Anchor offset: ${anchorTop}`);
    await page.locator('#home-page').getByRole('link', { name: 'Open tools', exact: true }).first().click();
    await page.getByRole('heading', { name: 'Free Browser-Based Cheminformatics Tools' }).waitFor();
    await page.goBack();
    await page.locator('#home-title').waitFor();
    const brokenLinks = await page.locator('#home-page a').evaluateAll(links => links.filter(link => {
      const href = link.getAttribute('href');
      return !href || href === '#' || (href.startsWith('#') && !document.getElementById(href.slice(1)));
    }).map(link => link.textContent));
    assert.deepEqual(brokenLinks, []);
    await page.emulateMedia({ reducedMotion: 'reduce' });
    if (process.env.AXE_SCRIPT) {
      await page.addScriptTag({ path: process.env.AXE_SCRIPT });
      for (const width of [1440, 390]) {
        await page.setViewportSize({ width, height: 900 });
        const violations = await page.evaluate(async () => {
          const result = await axe.run(document, { runOnly: { type: 'tag', values: ['wcag2a', 'wcag2aa', 'wcag21aa'] } });
          return result.violations.map(({ id, impact, nodes }) => ({ id, impact, nodes: nodes.map(node => ({ target: node.target, summary: node.failureSummary })) }));
        });
        assert.deepEqual(violations, [], `Accessibility at ${width}px`);
        console.log(`Accessibility ${width}px: no WCAG A/AA violations detected.`);
      }
    }
    assert.deepEqual(errors, []);
    assert.deepEqual(layoutIssues, [], 'Responsive layout regressions');
    console.log('PASS: real protein preview, drag rotation, reduced motion, six viewports, application preview dialogs, anchors, and tool navigation including the return from SMILES to SVG.');
  } finally {
    await browser.close();
  }
})().catch(error => { console.error(error); process.exitCode = 1; });
