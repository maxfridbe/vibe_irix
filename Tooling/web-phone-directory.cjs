// Exercise the actual WASM shell with touch input and an isolated browser filesystem.
const {chromium} = require('playwright-core');
const assert = require('node:assert/strict');

(async () => {
    const browser = await chromium.launch({
        executablePath: process.env.CHROMIUM,
        args: ['--enable-unsafe-swiftshader', '--use-angle=swiftshader'],
    });
    try {
        const page = await browser.newPage({
            viewport: {width: 390, height: 844}, isMobile: true, hasTouch: true,
        });
        const errors = [];
        page.on('pageerror', error => errors.push(error.message));
        await page.addInitScript(() => {
            window.showDirectoryPicker = async () => {
                const parent = await navigator.storage.getDirectory();
                const dir = await parent.getDirectoryHandle('vibeirix', {create: true});
                await dir.getFileHandle('example.txt', {create: true});
                return parent;
            };
        });
        await page.goto(process.env.WEB_URL || 'http://127.0.0.1:8091');
        await page.waitForFunction(() => !document.querySelector('#loading'), null, {timeout: 120000});
        await page.touchscreen.tap(170, 350);
        await page.locator('#directory-connect').tap();
        const status = page.locator('#directory-status');
        await status.waitFor({state: 'visible'});
        assert.match(await status.innerText(), /Connected vibeirix at \/mnt\/web/);
        await page.waitForFunction(() => {
            const mount = window.vibeIrixDirectory;
            return mount.openRequested === false && mount.files.has('/example.txt');
        });
        assert.ok(await page.locator('#directory-panel').isHidden());
        assert.ok(await page.locator('#directory-error').isHidden());
        if (process.env.PHONE_SCREENSHOT) {
            await page.waitForTimeout(900);
            await page.screenshot({path: process.env.PHONE_SCREENSHOT});
        }
        assert.deepEqual(errors, []);
        console.log('Phone folder confirmation and WASM file manager request passed.');
    } finally {
        await browser.close();
    }
})().catch(error => { console.error(error); process.exitCode = 1; });
