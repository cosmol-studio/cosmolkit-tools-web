// Run against a running dev server with Playwright installed.
const assert = require('node:assert/strict');
const { chromium } = require(process.env.PLAYWRIGHT_MODULE || 'playwright');

(async () => {
  const browser = await chromium.launch({
    headless: true,
    ...(process.env.CHROMIUM_PATH ? { executablePath: process.env.CHROMIUM_PATH } : {}),
  });
  try {
    const context = await browser.newContext({ permissions: ['clipboard-read', 'clipboard-write'] });
    const page = await context.newPage();
    const errors = [];
    page.on('pageerror', error => errors.push(error.message));
    page.setDefaultTimeout(120000);
    await page.goto(`${process.env.TEST_BASE_URL || 'http://127.0.0.1:8090'}/format-converter`);
    const input = page.locator('#converter-input');
    await input.waitFor();
    const format = page.locator('#input-format');
    const output = page.locator('#converter-output');
    const paste = files => page.evaluate(files => {
      const transfer = new DataTransfer();
      for (const file of files) transfer.items.add(new File([file.text], file.name));
      const event = new ClipboardEvent('paste', { bubbles: true, cancelable: true, clipboardData: transfer });
      return document.querySelector('#converter-input').dispatchEvent(event);
    }, files);
    const waitForInput = value => page.waitForFunction(value =>
      document.querySelector('#converter-input').value === value, value);

    // Real text paste must retain selection replacement and native undo.
    await input.fill('CCO');
    await input.evaluate(element => { element.focus(); element.setSelectionRange(1, 2); });
    await page.evaluate(() => navigator.clipboard.writeText('N'));
    await page.keyboard.press('Control+V');
    await waitForInput('CNO');
    await page.keyboard.press('Control+Z');
    await waitForInput('CCO');

    assert.equal(await paste([{ name: 'ethanol.SMI', text: 'CCO' }]), false);
    await page.getByText('Loaded: ethanol.SMI', { exact: true }).waitFor();
    assert.equal(await format.inputValue(), 'smiles');
    const sdf = await output.inputValue();
    assert(sdf.includes('V2000'));
    await paste([{ name: 'ethanol.SDF', text: sdf }]);
    await waitForInput(sdf);
    assert.equal(await format.inputValue(), 'sdf');

    // File picker and paste use the same import path, including format inference.
    await page.locator('input[type=file]').setInputFiles({
      name: 'methane.smiles', mimeType: 'text/plain', buffer: Buffer.from('C'),
    });
    await waitForInput('C');
    assert.equal(await format.inputValue(), 'smiles');

    for (const [files, message] of [
      [[{ name: 'image.png', text: 'not a molecule' }], 'Unsupported file type. Choose a molecular file or plain text.'],
      [[{ name: 'large.sdf', text: 'x'.repeat(2000001) }], 'File is too large (maximum 2 MB of text).'],
      [[{ name: 'one.smi', text: 'O' }, { name: 'two.smi', text: 'N' }], 'Import one molecular file at a time.'],
    ]) {
      await paste(files);
      await page.getByText(message, { exact: true }).waitFor();
      assert.equal(await input.inputValue(), 'C');
    }

    // Both events occur before File.text() resolves, so an edit must win.
    await page.evaluate(() => {
      const element = document.querySelector('#converter-input');
      const transfer = new DataTransfer();
      transfer.items.add(new File(['CCO'], 'slow.smi'));
      element.dispatchEvent(new ClipboardEvent('paste', { bubbles: true, cancelable: true, clipboardData: transfer }));
      Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, 'value').set.call(element, 'N');
      element.dispatchEvent(new Event('input', { bubbles: true }));
    });
    await page.waitForTimeout(500);
    assert.equal(await input.inputValue(), 'N');
    assert.equal(await page.getByText('Loaded: slow.smi', { exact: true }).count(), 0);

    await page.evaluate(() => {
      const element = document.querySelector('#converter-input');
      for (const [name, text] of [['first.smi', 'O'], ['latest.smi', 'CC']]) {
        const transfer = new DataTransfer();
        transfer.items.add(new File([text], name));
        element.dispatchEvent(new ClipboardEvent('paste', { bubbles: true, cancelable: true, clipboardData: transfer }));
      }
    });
    await page.getByText('Loaded: latest.smi', { exact: true }).waitFor();
    assert.equal(await input.inputValue(), 'CC');
    if (process.env.SCREENSHOT_DIR) {
      await page.getByText('Import one molecular file at a time.', { exact: true }).waitFor({ state: 'hidden' });
      await page.screenshot({ path: `${process.env.SCREENSHOT_DIR}/import-desktop.png`, fullPage: true });
    }

    await page.setViewportSize({ width: 390, height: 844 });
    await paste([{ name: 'mobile.smi', text: 'CO' }]);
    await waitForInput('CO');
    assert(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
    if (process.env.SCREENSHOT_DIR) {
      await page.screenshot({ path: `${process.env.SCREENSHOT_DIR}/import-mobile.png`, fullPage: true });
    }
    assert.deepEqual(errors, []);
    console.log('PASS: text paste/undo, file paste/picker, format inference, validation, edit race, mobile.');
  } finally {
    await browser.close();
  }
})().catch(error => { console.error(error); process.exitCode = 1; });
