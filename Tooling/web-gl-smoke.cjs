#!/usr/bin/env node
// Run against a local web package; Playwright is only a test dependency.
const {chromium}=require('playwright-core');
const {execFileSync}=require('node:child_process');
const assert=require('node:assert/strict');
(async()=>{
 const browser=await chromium.launch({executablePath:process.env.CHROMIUM,headless:true,args:['--no-sandbox','--enable-unsafe-swiftshader','--use-angle=swiftshader']});
 try {
  const page=await browser.newPage({viewport:{width:1280,height:800}}),errors=[];
  page.on('pageerror',e=>errors.push(String(e)));
  async function words(file){await page.screenshot({path:file});return execFileSync('tesseract',[file,'stdout','--psm','11','tsv'],{stdio:['ignore','pipe','ignore']}).toString().split('\n').slice(1).map(line=>line.split('\t')).filter(c=>c.length>=12).map(c=>({text:c[11],x:+c[6]+c[8]/2,y:+c[7]+c[9]/2}));}
  async function find(text,file){for(let i=0;i<20;i++){const w=await words(file),hit=w.find(w=>w.text.toLowerCase()===text.toLowerCase());if(hit)return hit;await page.waitForTimeout(500);}throw Error('Missing '+text);}
  await page.goto(process.env.WEB_URL||'http://127.0.0.1:8092');
  await page.waitForFunction(()=>!document.querySelector('#loading'),{},{timeout:90000});
  await page.locator('#game-canvas').click({position:{x:1100,y:700}});
  await page.locator('#directory-fallback').click();
  await page.mouse.dblclick(84,411,{delay:140});
  let jot=await find('Jot','screenshots/web-gl-catalog.png');
  await page.mouse.dblclick(jot.x,jot.y+50,{delay:140});
  await find('Wireframe','screenshots/web-glteapot.png');
  await page.waitForTimeout(1500);
  let spin=await find('Spin','screenshots/web-glteapot.png');
  await page.mouse.click(spin.x-30,spin.y);
  await page.waitForTimeout(500);
  let wire=await find('Wireframe','screenshots/web-glteapot.png');
  await page.mouse.click(wire.x-35,wire.y);
  await page.waitForTimeout(1000);
  await words('screenshots/web-glteapot-wire.png');
  assert.deepEqual(errors,[]);
  console.log('Web glteapot launch, controls and rendering passed');
 } finally {await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1;});
