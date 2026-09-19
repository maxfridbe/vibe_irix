#!/usr/bin/env node
// Requires playwright-core, Chromium and tesseract. Uses an isolated browser profile.
// Serve Artifacts/packages/web/<version>/<profile>; set WEB_URL, CHROMIUM and NODE_PATH as needed.
const {chromium} = require('playwright-core');
const {execFileSync} = require('node:child_process');
const assert = require('node:assert/strict');
const fs = require('node:fs');
process.chdir(require('node:path').resolve(__dirname, '..'));
const origin = process.env.WEB_URL || 'http://127.0.0.1:8080';
const output = 'screenshots';
(async () => {
    fs.mkdirSync(output, {recursive:true});
    const browser = await chromium.launch({executablePath:process.env.CHROMIUM, headless:true,
        args:['--no-sandbox','--enable-unsafe-swiftshader','--use-angle=swiftshader']});
    try {
        const page = await browser.newPage({viewport:{width:1280,height:800}});
        const errors=[];
        page.on('pageerror',e=>errors.push(String(e)));
        async function capture(name) {
            const file=`${output}/${name}.png`;
            await page.screenshot({path:file});
            return execFileSync('tesseract',[file,'stdout','--psm','11'],{stdio:['ignore','pipe','ignore']}).toString();
        }
        async function click(x,y) {
            await page.mouse.move(x,y); await page.mouse.down();
            await page.waitForTimeout(80); await page.mouse.up(); await page.waitForTimeout(400);
        }
        async function waitText(name,text) {
            for(let i=0;i<15;i++) {
                const result=await capture(name);
                if(result.includes(text)) return result;
                await page.waitForTimeout(500);
            }
            throw Error(`${text} missing from ${name}`);
        }
        await page.goto(origin);
        await page.waitForFunction(()=>!document.querySelector('#loading'),{},{timeout:60000});
        await waitText('web-desktop','winterm');
        await page.locator('#game-canvas').click({position:{x:1100,y:700}});
        await page.locator('#directory-fallback').click();
        await click(915,218);
        await page.keyboard.type('echo browser-persistence > /mnt/web/check.txt',{delay:20});
        await page.keyboard.press('Enter');
        await page.waitForTimeout(500);
        assert.equal(await page.evaluate(()=>JSON.parse(localStorage.getItem('vibeirix.files.v1'))['/check.txt']), 'browser-persistence');
        await page.reload();
        await page.waitForFunction(()=>!document.querySelector('#loading'),{},{timeout:60000});
        await waitText('web-reloaded','winterm');
        await page.locator('#game-canvas').click({position:{x:1100,y:700}});
        await page.locator('#directory-fallback').click();
        assert.equal(await page.evaluate(()=>JSON.parse(localStorage.getItem('vibeirix.files.v1'))['/check.txt']), 'browser-persistence');
        const source = `
const helper = require('./helper.ts');
const wasm = irix.wasm.load('/usr/people/guest/demos/math.wasm');
let clicks = 0;
app.startWindow('check',{title:'Web platform check',width:450,height:450})
 .label('Loading...', {id:'status'})
 .label('WASM and modules: '+wasm.exports.add(helper.value, 2))
 .label('Clicks: 0',{id:'count'})
 .button('Count',()=>app.modifyLabel('count').setText('Clicks: '+(++clicks)).endModify())
 .image('${origin}/logo.svg',{height:130}).endWindow();
fetch('${origin}/version.txt').then(r=>r.text()).then(t=>app.modifyLabel('status').setText('Fetch OK: '+t).endModify())
 .catch(e=>app.modifyLabel('status').setText(String(e)).endModify());`;
        await page.evaluate(source=>{
            const files=JSON.parse(localStorage.getItem('vibeirix.files.v1'));
            files['/Web-check.ts']=source; files['/helper.ts']='const value: number = 40; module.exports = {value};';
            localStorage.setItem('vibeirix.files.v1',JSON.stringify(files));
        },source);
        await click(360,108); // focus the directory window
        await click(360,108); // platform mount
        await waitText('web-storage','helper.ts');
        await click(285,260); // Web-check.ts
        await click(333,444); // Open selected
        await waitText('web-editor','Web-check.ts');
        await click(705,266); // Run TS
        const result=await waitText('web-fetch-image','Fetch OK:');
        assert.match(result,/WASM and modules: 42/);
        await click(442,264); // Count
        await waitText('web-typescript','Clicks: 1');
        await page.locator('canvas').focus();
        await page.keyboard.down('Control'); await page.waitForTimeout(800);
        await page.keyboard.press('-'); await page.waitForTimeout(800);
        await page.keyboard.up('Control');
        await waitText('web-scaled','90%');
        await page.locator('canvas').focus();
        await page.keyboard.down('Control'); await page.waitForTimeout(800);
        await page.keyboard.press('0'); await page.waitForTimeout(800);
        await page.keyboard.up('Control');
        assert.deepEqual(errors,[]);
        console.log('Browser: startup, keyboard, persistent files, TypeScript callbacks, local modules, WASM, fetch, image rendering and UI zoom passed.');
    } finally { await browser.close(); }
})().catch(e=>{ console.error(e); process.exitCode=1; });
