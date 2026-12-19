import {verify} from './checks.mjs';
import {chromium} from 'playwright-core';
import {spawn} from 'node:child_process';
import {createInterface} from 'node:readline';
import {once} from 'node:events';
import {networkInterfaces} from 'node:os';
import {pathToFileURL} from 'node:url';
import assert from 'node:assert/strict';

const test = process.argv.includes('--test');
assert(Object.values(networkInterfaces()).flat().every(i=>i.internal), 'Perlu isolasi jaringan');
const browser = await chromium.launch({
  executablePath:process.env.CHROME_BIN || '/usr/bin/google-chrome',
  headless:test, args:['--allow-loopback-in-peer-connection','--disable-features=WebRtcHideLocalIpsWithMdns']
});
const host=spawn('../target/debug/deskrelay-h2',[],{stdio:['pipe','pipe','inherit']});
const exit=once(host,'close');
host.stdin.on('error', () => { void browser.close(); });
const lines=createInterface({input:host.stdout});
try {
  const page=await browser.newPage({viewport:test?{width:960,height:720}:null});
  host.once('exit',()=>{void browser.close()});
  await page.exposeFunction('requestFrame',()=>host.stdin.write('keyframe\n'));
  await page.goto(pathToFileURL(process.cwd()+'/index.html').href);
  const {value}=await lines[Symbol.asyncIterator]().next();
  if(!value) throw Error('Offer lokal tidak tersedia');
  const answer=await page.evaluate(sdp=>window.connect(sdp), JSON.parse(value).offer);
  host.stdin.write(JSON.stringify(answer)+'\n');
  await page.waitForFunction(()=>window.stats?.decoded>=10,null,{timeout:15000});
  if(test){
    await verify(page, host.stdin);
  } else {
    await page.waitForEvent('close',{timeout:0});
  }
} finally {
  host.stdin.end();
  await browser.close();
  const [code]=await exit;
  if(code!==0) process.exitCode=1;
}
