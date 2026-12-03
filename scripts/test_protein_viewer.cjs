// TEST_BASE_URL, PLAYWRIGHT_MODULE, CHROMIUM_PATH and PROTEIN_CIF_FIXTURE are optional.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const {chromium} = require(process.env.PLAYWRIGHT_MODULE || 'playwright');

async function assertCentered(page, canvas, label) {
  const png = await canvas.screenshot();
  const bounds = await page.evaluate(async (base64) => {
    const image = await createImageBitmap(await (await fetch('data:image/png;base64,' + base64)).blob());
    const { width, height } = image;
    const copy = new OffscreenCanvas(width, height).getContext('2d');
    copy.drawImage(image, 0, 0);
    const { data } = copy.getImageData(0, 0, width, height);
    let left = width, top = height, right = -1, bottom = -1;
    for (let y = 0; y < height; y++) {
      for (let x = 0; x < width; x++) {
        const i = (y * width + x) * 4;
        const contrast = Math.abs(data[i] - data[0])
          + Math.abs(data[i + 1] - data[1])
          + Math.abs(data[i + 2] - data[2]);
        if (contrast < 45) continue;
        left = Math.min(left, x);
        top = Math.min(top, y);
        right = Math.max(right, x);
        bottom = Math.max(bottom, y);
      }
    }
    return { width, height, left, top, right, bottom };
  }, png.toString('base64'));
  const { width, height, left, top, right, bottom } = bounds;
  assert(right > left && bottom > top, `${label}: no structure rendered`);
  assert(left > 2 && top > 2 && right < width - 3 && bottom < height - 3,
    `${label}: clipped structure ${JSON.stringify(bounds)}`);
  assert(Math.abs((left + right) / 2 - width / 2) < width * 0.12
    && Math.abs((top + bottom) / 2 - height / 2) < height * 0.12,
    `${label}: off-center structure ${JSON.stringify(bounds)}`);
  return png;
}

(async () => {
 const browser = await chromium.launch({headless:true, ...(process.env.CHROMIUM_PATH ? {executablePath:process.env.CHROMIUM_PATH} : {})});
 try {
  const page = await browser.newPage({viewport:{width:1440,height:1050}});
  page.setDefaultTimeout(120000);
  const errors=[]; page.on('pageerror',e=>errors.push(e.message));
  await page.goto(`${process.env.TEST_BASE_URL || 'http://127.0.0.1:8094'}/protein-viewer`,{waitUntil:'domcontentloaded'});
  const idle = () => page.waitForFunction(() => { const b=[...document.querySelectorAll('button')].find(b=>b.textContent==='Reset view');return b && !b.disabled; });
  await page.getByText(/1 chains · 226 residues/).waitFor(); await idle();
  await page.getByRole('checkbox', { name: 'Rainbow by residue', exact:true }).waitFor();
  assert.equal(await page.locator('textarea').count(),0);
  assert.equal(await page.getByRole('button', {name:'Lysozyme (1LYZ)', exact:true}).count(), 0);
  for (const width of [1440, 390, 320]) {
   await page.setViewportSize({width, height:1050});
   const first = await page.getByRole('button', {name:'GFP (1EMA)', exact:true}).boundingBox();
   const second = await page.getByRole('button', {name:'Hemoglobin (4HHB)', exact:true}).boundingBox();
   assert(Math.abs(first.y - second.y) < 2, 'examples must share one row');
   assert(first.x + first.width <= second.x + 1, 'examples must not overlap');
  }
  await page.setViewportSize({width:1440, height:1050});
  await page.getByRole('button',{name:'Hemoglobin (4HHB)',exact:true}).click();
  await page.getByText(/4 chains · 574 residues/).waitFor(); await idle();
  await page.locator('#protein-id').fill('1lyz');
  await page.locator('#protein-id').press('Enter');
  await page.getByText(/129 residues/).waitFor(); await idle();
  await page.locator('#protein-id').fill('abcd');
  await page.getByRole('button',{name:'Download & render',exact:true}).click();
  await page.getByRole('alert').filter({hasText:'four-character'}).waitFor();
  await page.route('https://files.rcsb.org/download/0ZZZ.cif',route=>route.fulfill({status:404,body:'Not found'}));
  await page.locator('#protein-id').fill('0ZZZ');
  await page.getByRole('button',{name:'Download & render',exact:true}).click();
  await page.getByRole('alert').filter({hasText:'was not found'}).waitFor(); await idle();
  await page.route('https://files.rcsb.org/download/0ZZY.cif',route=>route.abort());
  await page.locator('#protein-id').fill('0ZZY');
  await page.getByRole('button',{name:'Download & render',exact:true}).click();
  await page.getByRole('alert').filter({hasText:'Download failed'}).waitFor(); await idle();
  await page.route('https://files.rcsb.org/download/0ZZX.cif',route=>route.fulfill({status:200,body:'not a structure'}));
  await page.locator('#protein-id').fill('0ZZX');
  await page.getByRole('button',{name:'Download & render',exact:true}).click();
  await page.getByRole('alert').filter({hasText:'Could not read the protein'}).waitFor(); await idle();
  assert(await page.getByText('1LYZ',{exact:true}).isVisible());
  assert(await page.getByRole('status').filter({hasText:'129 residues'}).isVisible());
  await page.getByRole('button',{name:'GFP (1EMA)',exact:true}).click();
  await page.getByText(/226 residues/).waitFor(); await idle();
  const canvas=page.locator('#protein-viewer-canvas');
  const initial=await assertCentered(page, canvas, 'GFP cartoon');
  const lighting=page.getByLabel('Lighting', {exact:true});
  await lighting.selectOption('flat'); await idle();
  assert(!initial.equals(await assertCentered(page, canvas, 'Flat GFP cartoon')));
  await lighting.selectOption('soft'); await idle();
  await canvas.hover();
  const scrollBefore = await page.evaluate(() => window.scrollY);
  await page.mouse.wheel(0, 160);
  await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
  assert.equal(await page.evaluate(() => window.scrollY), scrollBefore, 'canvas zoom must not scroll the page');
  assert(!initial.equals(await canvas.screenshot()), 'the wheel must still zoom the structure');
  await page.mouse.move(10, 500);
  await page.mouse.wheel(0, 160);
  await page.waitForFunction(y => window.scrollY > y, scrollBefore);
  await page.getByRole('button', { name: 'Reset view', exact: true }).click();
  await idle();
  for(const style of ['ses','sas']) {
   await page.locator('#protein-style').selectOption(style); await idle();
   assert(await page.getByRole('checkbox', { name: 'White surface', exact:true }).isChecked());
   assert.equal(await page.getByRole('alert').count(),0);
   await page.waitForTimeout(500);
   assert(!initial.equals(await assertCentered(page, canvas, style)));
  }
  const surface = await canvas.screenshot();
  await page.locator('#protein-file').setInputFiles({name:'broken.pdb',mimeType:'text/plain',buffer:Buffer.from('not a structure')});
  await page.getByRole('alert').waitFor(); await idle();
  assert(await page.getByText('1EMA',{exact:true}).isVisible());
  assert(await page.getByRole('status').filter({hasText:'226 residues'}).isVisible());
  assert.equal(await page.locator('#protein-style').inputValue(),'sas');
  assert(surface.equals(await canvas.screenshot()),'A failed import must keep the displayed surface');
  await page.getByRole('button', { name: 'Reset view', exact:true }).click(); await idle();
  assert.equal(await page.getByRole('alert').count(),0);
  await page.locator('#protein-file').setInputFiles('assets/proteins/1crn.pdb');
  await page.getByText('1crn.pdb',{exact:true}).waitFor(); await idle();
  assert.equal(await page.getByRole('alert').count(),0);
  if(process.env.PROTEIN_CIF_FIXTURE) {
   await page.locator('#protein-file').setInputFiles(process.env.PROTEIN_CIF_FIXTURE);
   await page.getByText('1crn.cif',{exact:true}).waitFor(); await idle();
   assert.equal(await page.getByRole('alert').count(),0);
  }
  await page.locator('input[type=checkbox]').uncheck(); await idle();
  fs.mkdirSync('target/protein-review',{recursive:true});
  await page.screenshot({path:'target/protein-review/desktop.png',fullPage:true});
  await page.setViewportSize({width:390,height:844});
  assert(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth));
  await assertCentered(page, canvas, 'Mobile cartoon');
  await page.screenshot({path:'target/protein-review/mobile.png',fullPage:true});
  await page.getByRole('link',{name:'← All tools'}).click();
  await page.getByRole('link').filter({hasText:'Protein structure viewer'}).click();
  await page.getByText(/226 residues/).waitFor();
  assert.deepEqual(errors,[]);
  console.log('Protein viewer: live PDB downloads, examples, invalid ID/404, uploads, surfaces, lighting, color, mobile and remount passed');
 } finally { await browser.close(); }
})().catch(e=>{console.error(e);process.exitCode=1});
