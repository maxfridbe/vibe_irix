#!/usr/bin/env node
// Actual browser filesystem test; only the native picker is replaced with OPFS.
const {chromium} = require('playwright-core');
const assert = require('node:assert/strict');
process.chdir(require('node:path').resolve(__dirname, '..'));
(async () => {
 // Use an isolated on-disk profile. Chromium private contexts can crash reading OPFS handles from IndexedDB.
 const browser = await chromium.launchPersistentContext('',{viewport:{width:1280,height:800},executablePath:process.env.CHROMIUM, headless:true,
  args:['--no-sandbox','--enable-unsafe-swiftshader','--use-angle=swiftshader']});
 try {
  const page = await browser.newPage();
  const errors=[];page.on('pageerror',e=>errors.push(String(e)));
  await page.addInitScript(() => { window.showDirectoryPicker = () => navigator.storage.getDirectory(); });
  await page.goto(process.env.WEB_URL || 'http://127.0.0.1:8091');
  await page.waitForFunction(()=>!document.querySelector('#loading'), {}, {timeout:120000});
  await page.locator('#game-canvas').click({position:{x:1100,y:700}});
  await page.locator('#directory-panel').waitFor({state:'visible'});
  await page.screenshot({path:'screenshots/web-directory-prompt.png'});
  await page.locator('#directory-connect').click();
  await page.waitForFunction(()=>globalThis.vibeIrixDirectory?.generation > 0);
  await page.locator('#directory-panel').waitFor({state:'hidden'});
  await page.waitForTimeout(1200);
  await page.keyboard.down('Control'); await page.waitForTimeout(800);
  await page.keyboard.press('-'); await page.waitForTimeout(800);
  await page.keyboard.up('Control');
  const hasScale = (text, scale) => Math.abs(Number(text.match(/VibeIrix\*uiScale: ([^\n]+)/)?.[1]) - scale) < 0.001;
  async function settings() {
   return page.evaluate(async () => {
    const root=await navigator.storage.getDirectory();
    const folder=await root.getDirectoryHandle('vibeirix');
    const file=await folder.getFileHandle('.Xdefaults');
    return (await file.getFile()).text();
   }).catch(()=> '');
  }
  for(let i=0;i<100 && !hasScale(await settings(), 0.9);i++) await page.waitForTimeout(100);
  assert.ok(hasScale(await settings(), 0.9), await settings());
  await page.screenshot({path:'screenshots/web-directory-settings.png'});
  await page.reload();
  await page.waitForFunction(()=>!document.querySelector('#loading'), {}, {timeout:120000});
  await page.waitForTimeout(1200);
  if (!await page.evaluate(()=>globalThis.vibeIrixDirectory?.generation > 0)) {
    await page.locator('#game-canvas').click({position:{x:1100,y:700}});
    await page.locator('#directory-connect').click();
  }
  await page.waitForFunction(()=>globalThis.vibeIrixDirectory?.generation > 0);
  await page.waitForTimeout(1500);
  assert.ok(hasScale(await settings(), 0.9), await settings());
  await page.waitForTimeout(1200);
  await page.keyboard.down('Control'); await page.waitForTimeout(800);
  await page.keyboard.press('-'); await page.waitForTimeout(800);
  await page.keyboard.up('Control');
  for(let i=0;i<100 && !hasScale(await settings(), 0.8);i++) await page.waitForTimeout(100);
  assert.ok(hasScale(await settings(), 0.8), await settings());
  assert.deepEqual(errors, []);
  console.log('Browser first-touch prompt, async filesystem writes, zoom persistence and reload restoration pass (picker backed by real OPFS).');
 } finally { await browser.close(); }
})().catch(error=>{console.error(error);process.exit(1);});
