// Loaded only from the in-memory desktop origin. No listener, URL parameters,
// command strings, arbitrary file paths or JavaScript evaluation in this bridge.
import {health, rankAccounts} from './insights.js';

const macHandler = location.protocol==='file:' && globalThis.webkit?.messageHandlers?.accountSwitch;
const wire = macHandler ? {
    addEventListener(_,fn){
        this.reply=fn;
        window.addEventListener('account-switch-refresh',()=>fn({data:{event:'refreshed'}}));
    },
    postMessage(envelope){
        const seq = envelope.seq;
        macHandler.postMessage(envelope).then(result=>this.reply({data:{seq,result}}),
            ()=>this.reply({data:{seq,result:{ok:false,error:'The Mac app is unavailable.'}}}));
    }
} : globalThis.chrome?.webview;
if (!wire || (!macHandler && location.origin !== 'https://account-switch.invalid') || window.top !== window) {
    throw new Error('The desktop bridge requires its bundled host.');
}
const pending = new Map();
const listeners = new Set();
const id = 'account-switch-desktop';
const isolated = new URLSearchParams(location.search).get('demo') === '1';
let releaseDue = 0;
let counter = 0, generation = 0, current, due = 0, polling = false, lastAutomatic = 0;
const notify = event => {
    for (const listener of listeners) listener({event}, {id});
};
function observe(state) {
    if (!state?.settings || !Array.isArray(state.accounts)) return;
    const prior = current;
    // Store only the few flags needed by the background scheduler.
    current = {monitor:state.settings.monitor && !state.locked, reset:state.settings.autoReset,
        pin:!!state.security?.pin, locked:state.locked, lockAt:state.security?.lockAt};
    if (!state.capabilities?.updates || !state.settings.checkReleases || state.locked) releaseDue=0;
    else {
        const seen=Date.parse(state.release?.checkedAt);
        if (Number.isFinite(seen) && seen<=Date.now() && seen>Date.now()-3600000) releaseDue=seen+3600000;
        else if(!releaseDue) releaseDue=Date.now()+5000;
    }
    if (!current.monitor) due = 0;
    else if (!due || !prior?.monitor || prior.reset !== current.reset) {
        due = Date.now() + (current.reset ? 60000 : 300000);
    }
    if (current.locked && prior && !prior.locked) notify('locked');
}
wire.addEventListener('message', ({data}) => {
    if (data?.event === 'refreshed' || data?.event === 'locked') {
        generation++;
        notify(data.event);
        return;
    }
    const resolve = pending.get(data?.seq);
    if (!resolve) return;
    pending.delete(data.seq);
    if (data.result?.ok) observe(data.result.state);
    resolve(data.result ?? {ok:false,error:'No response from Account Switcher.'});
});
function call(request) {
    if (isolated || pending.size >= 96) return Promise.resolve({ok:false,error:'Request unavailable.'});
    return new Promise(resolve => {
        const seq = ++counter;
        pending.set(seq, resolve);
        try { wire.postMessage({seq,request}); }
        catch { pending.delete(seq); resolve({ok:false,error:'The desktop app is unavailable.'}); }
    });
}
function sendMessage(request) {
    if (!['status','waitrefresh','asset','history','diagnostics'].includes(request.op)) generation++;
    return call(request);
}
Object.defineProperty(globalThis, 'accountSwitchDesktop', {value:Object.freeze({
    id, sendMessage, onMessage:{addListener:fn=>listeners.add(fn)},
    getManifest:()=>({version:document.querySelector('meta[name="app-version"]').content}),
    closeDemo:()=>{if (isolated) wire.postMessage({closeDemo:true});}
})});

// Keep interactive actions ahead of the remaining scheduled work. The Rust
// store checks the active identity, remaining allowance and cooldown again.
async function tick() {
    if (isolated || polling || !current || pending.size) return;
    const now = Date.now(), epoch = generation;
    const lockDue = current.pin && !current.locked && current.lockAt && now >= current.lockAt;
    if (!lockDue && releaseDue && now>=releaseDue) {
        releaseDue=now+3600000;
        polling=true;
        try {
            const r=await call({op:'checkrelease',confirmed:true,automatic:true});
            if(r?.state?.release?.newer) notify('refreshed');
        } finally {polling=false;}
        return;
    }
    if (!lockDue && (!due || now < due)) return;
    polling = true;
    try {
        let result = await call({op:'status'});
        if (!result?.ok || !due || now < due || result.state?.locked || result.state?.busy) return;
        due = Date.now() + (current.reset ? 60000 : 300000);
        const profiles = result.state.accounts.slice().sort((a,b)=>Number(!!b.active)-Number(!!a.active));
        if(result.state.capabilities?.fastRefresh&&profiles.length){
            if(result.state.refreshing || epoch!==generation || !current.monitor)return;
            result=await call({op:'startrefresh',automatic:true});
            while(epoch===generation&&result?.ok&&result.state.refreshing&&!result.state.locked){
                await new Promise(resolve=>setTimeout(resolve,350));
                result=await call({op:'status'});
            }
            if(!result?.ok||result.state.locked)return;
        }else for (const profile of profiles) {
            if (epoch !== generation || !current.monitor || result.state.busy) return;
            result = await call({op:'refresh',id:profile.id,automatic:true});
            if (!result?.ok || result.state.locked) return;
        }
        const state = result.state;
        if (epoch === generation && state.settings.autoSwitch && state.settings.monitor &&
            !state.busy && now-lastAutomatic >= 900000 &&
            health(state.accounts.find(a=>a.active && a.provider==='codex')) === 'exhausted') {
            const target = rankAccounts(state.accounts)[0];
            if (target) {
                lastAutomatic = Date.now();
                await call({op:'switch',id:target.id,force:false,verify:true,confirmed:true,automatic:true});
            }
        }
        if (epoch===generation) notify('refreshed');
    } finally { polling = false; }
}
if (!isolated) setInterval(()=>tick().catch(()=>{}), 1000);
