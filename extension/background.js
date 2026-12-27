// Single trusted transport. No website listeners, content scripts or ports.
// An open native port keeps the service worker alive through OAuth and switches.
import {installer,expectedConnector,installerSha256} from './release.js';
import {health,rankAccounts} from './insights.js';
const HOST='com.accountswitch.connector';
const alarm='account-switch-poll', lockAlarm='account-switch-lock';
let port=null, idleTimer, lastLow='', chain=Promise.resolve(), watchingLogin=false;
let pollRunning=false, generation=0;
const ops=new Set(['status','switch','refresh','startrefresh','waitrefresh','subscription','register','login','cancel','remove','pin','note','settings','move','style','asset','history','diagnostics','project','launch','security','wipe','backup','repair']);
function failure(error,disconnected=false){return {ok:false,error,disconnected};}
function serialize(fn){
    const next=chain.then(fn,fn);
    chain=next.catch(()=>{});
    return next;
}
let idleDelay=12000;
function closeIdle(state){
    clearTimeout(idleTimer);
    // A short-lived history or photo response has no settings. Keep the
    // last known policy until the next full state arrives.
    if(state?.settings || state?.locked){
        idleDelay=state?.settings?.keepReaders && !state.locked && !state.security?.pin &&
            !state.settings.liveBilling && !state.settings.autoReset?62000:12000;
    }
    idleTimer=setTimeout(()=>{
        if(port){const done=port;port=null;done.disconnect();}
        watchingLogin=false;
    },watchingLogin?660000:idleDelay);
}
function native(request){
    clearTimeout(idleTimer);
    return new Promise(resolve=>{
        try{
            const client=port??=chrome.runtime.connectNative(HOST);
            const finish=message=>{
                client.onDisconnect.removeListener(disconnect);
                client.onMessage.removeListener(finish);
                clearTimeout(timer);
                watchingLogin=message?.state?.busy==='login'||!!message?.state?.refreshing||(watchingLogin&&!message?.state);
                closeIdle(message?.state);
                resolve(message);
            };
            const disconnect=()=>{
                void chrome.runtime.lastError;
                if(port===client)port=null;
                watchingLogin=false;
                finish(failure(request.op==='status'?'Connector unavailable. Open setup, then check the connection.':
                    'Connector disconnected. Verify the active profile before trying again.',true));
            };
            const timer=setTimeout(()=>{
                if(port===client)port=null;
                finish(failure('Timed out. Verify your current profile before retrying.',true));
                client.disconnect();
            },request.op==='refresh'?270000:request.verify||['project','backup','security'].includes(request.op)?240000:110000);
            client.onDisconnect.addListener(disconnect);
            client.onMessage.addListener(finish);
            client.postMessage(request);
        }catch{
            port=null;
            resolve(failure('Unable to reach Account Switcher. Reopen the extension.',true));
        }
    });
}
function newer(v,current){
    const now=current.split('.').map(Number), next=v.split('.').map(Number);
    for(let i=0;i<3;i++){if(next[i]!==now[i]) return next[i]>now[i];}
    return false;
}
async function download(){
    const platform=await chrome.runtime.getPlatformInfo();
    if(platform.os==='mac'){
        // Never offer a Windows executable on macOS. The Mac setup is in the Mac Chrome archive.
        if(installer!=='https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/releases/download/v'+expectedConnector+'/Account-Switch-Setup.exe'){
            return failure('Open Codex and Antigravity Account Switcher Setup.app in the Mac package, then check the connection.',true);
        }
        const url=installer.replace(/Account-Switch-Setup\.exe$/,'Codex-and-Antigravity-Account-Switcher-Chrome-macOS-universal.zip');
        try{
            await chrome.tabs.create({url,active:false});
            return {ok:true,downloaded:true,message:'Open Codex and Antigravity Account Switcher Setup.app in the downloaded Mac package.'};
        }catch{return failure('Could not open the Mac package.',true);}
    }
    if(platform.os!=='win'||platform.arch!=='x86-64'){
        return failure('This setup build supports Windows x64. Other platforms need a matching native build.',true);
    }
    if(!installer)return failure('This private source build has no hosted setup. Open Account-Switch-Setup.exe from the release folder and check the connection.',true);
    // Release URL is pinned at packaging time. No URL is accepted from a page,
    // account record, remote version feed, notification, or native response.
    try{
        const url=new URL(installer);
        if(!(url.protocol==='https:'||(url.protocol==='http:'&&url.hostname==='127.0.0.1')) ||
           url.username||url.password||!url.pathname.endsWith('/Account-Switch-Setup.exe'))throw Error();
        await chrome.tabs.create({url:url.href,active:false});
        return {ok:true,downloaded:true,message:'Open the downloaded setup file to continue.'};
    }catch{return failure('Could not start setup. Check your connection and retry.',true);}
}
async function schedule(settings,count){
    const old=await chrome.alarms.get(alarm);
    if(!settings?.monitor||!count){if(old)await chrome.alarms.clear(alarm);return;}
    const minutes=settings.autoReset?1:5;
    if(old?.periodInMinutes!==minutes){
        await chrome.alarms.create(alarm,{delayInMinutes:minutes,periodInMinutes:minutes});
    }
}
// Remove the badge, companion and stale page data when idle, even without
// monitoring. Rust checks the deadline independently on every operation.
async function scheduleLock(state){
    const deadline=state.security?.lockAt;
    if(!state.locked&&state.security?.pin&&Number.isSafeInteger(deadline)&&deadline>0){
        const current=await chrome.alarms.get(lockAlarm);
        if(current?.scheduledTime!==deadline)await chrome.alarms.create(lockAlarm,{when:Math.max(deadline,Date.now()+350)});
    }else if(state.security)await chrome.alarms.clear(lockAlarm);
}
async function present(state,notify){
    if(state.locked){state.accounts=[];state.log=[];state.settings={...state.settings,monitor:false,badge:false,autoSwitch:false,autoReset:false};}
    const s=state.settings;
    state.updateAvailable=s.updates&&newer(expectedConnector,state.version);
    state.hosted=isHosted();
    if(state.diagnostics)state.diagnostics.hosted=state.hosted;
    if(state.locked&&!wasLocked && chrome.runtime.sendMessage)chrome.runtime.sendMessage({event:'locked'}).catch(()=>{});
    wasLocked=!!state.locked;
    syncCompanion(state);
    if(s.autoUpdate&&state.updateAvailable&&state.hosted&&!state.locked)queueUpdate().catch(()=>{});
    const a=state.accounts.find(x=>x.active&&x.provider==='codex')||state.accounts.find(x=>x.active);
    const n=a?.usage?.[s.window]??a?.usage?.weekly??a?.usage?.five??a?.usage?.thirty;
    const valid=Number.isFinite(n)&&!a?.error;
    const low=valid&&s.low>0&&n<=s.low;
    await chrome.action.setBadgeBackgroundColor({color:low?'#B83925':'#116553'});
    await chrome.action.setBadgeText({text:s.badge&&valid?Math.round(n)+'%':''});
    await schedule(s,state.accounts.length);
    await scheduleLock(state);
    if(!low){lastLow='';return;}
    if(notify&&lastLow!==a.id&&await chrome.permissions.contains({permissions:['notifications']})){
        const id='as-low-'+a.id;
        const existing=await chrome.notifications.getAll();
        if(!existing[id])await chrome.notifications.create(id,{type:'basic',iconUrl:'icons/128.png',
            title:'Codex and Antigravity Account Switcher',message:'Your active '+(a.provider==='codex'?'Codex':'Antigravity')+' profile has '+n+'% remaining.'});
        lastLow=a.id;
    }
}
async function handle(m){
    if(!m||typeof m!=='object')return failure('Invalid action.');
    if(m.op==='connect'||m.op==='update'){
        const current=await native({op:'status'});
        if(current?.ok){
            if(!newer(expectedConnector,current.state.version)){
                await present(current.state,false);
                return {...current,message:m.op==='update'?'Connector matches the installed extension.':'Connected.'};
            }
            // Let Windows replace the old binary while setup runs.
            endCompanion();
            if(port){const old=port;port=null;clearTimeout(idleTimer);old.disconnect();}
            if(isHosted() && await chrome.permissions.contains({permissions:['downloads']})){
                try{await queueUpdate(true);return {ok:true,downloaded:true,message:'Verified the installer. Open the saved setup file to run it.'};}
                catch{return failure('Update verification failed. Your installation was left unchanged.');}
            }
        }else if(!current?.disconnected)return current;
        else if(isHosted() && await chrome.permissions.contains({permissions:['downloads']})){
            try{await queueUpdate(true);return {ok:true,downloaded:true,message:'Verified the installer. Open the saved setup file to run it.'};}
            catch{return failure('The verified download failed. Check your connection before retrying.',true);}
        }
        return download();
    }
    if(m.op==='companion'){
        const r=await native({op:'status'});
        if(!r?.ok||r.state.locked)return failure('Unlock the account manager first.');
        if(!['start','stop'].includes(m.action))return failure('Unknown companion action.');
        companionPaused=m.action==='stop';
        if(companionPaused)endCompanion();
        else {try{await startCompanion();}catch{return failure('Could not start the Windows companion.');}}
        return r;
    }
    if(!ops.has(m.op))return failure('Unknown action.');
    const r=await native(m);
    if(!r?.ok){
        if(r?.disconnected)await chrome.action.setBadgeText({text:''});
        return r||failure('The connector did not return a response.');
    }
    if(['asset','history'].includes(m.op))return r;
    if(!r.state?.settings||!Array.isArray(r.state.accounts))return failure('Incompatible connector version.');
    if(m.op==='settings'||m.op==='style')companionPaused=false;
    // Badge or notification failures must never incorrectly report that a switch failed.
    // No alarm/storage roundtrips on each progress tick.
    if(!r.state.refreshing || r.state.locked)await present(r.state,m.op==='refresh'||!!r.state.refreshStats).catch(()=>{});
    return r;
}
chrome.runtime.onMessage.addListener((m,sender,respond)=>{
    if(!authorizedPage(sender))return false;
    if(m?.op==='openside'){
        // Keep this call in the gesture handler before any asynchronous work.
        const target=sender.tab?.windowId??chrome.windows?.WINDOW_ID_CURRENT??-2;
        try{chrome.sidePanel.open({windowId:target}).then(()=>respond({ok:true}),()=>respond(failure('Open Account Switcher from Chrome’s side panel menu.')));}
        catch{respond(failure('Side panel is unavailable.'));}
        return true;
    }
    if(m?.op==='dashboard'){dashboard(undefined,m.page,m.id).then(()=>respond({ok:true}),()=>respond(failure('Could not open the dashboard.')));return true;}
    if(m?.automatic){respond(failure('Invalid automatic request.'));return true;}
    if(!['status','waitrefresh','asset','history','diagnostics'].includes(m?.op))generation++;
    serialize(()=>handle(m)).then(respond,()=>respond(failure('Could not complete the request. Recheck the active account.')));
    return true;
});
// Give foreground actions priority between scheduled checks. A slow provider
// can delay an interactive switch by one check, never a queue of 64 checks.
async function scheduledChecks(){
    if(pollRunning)return;
    pollRunning=true;
    const epoch=generation;
    try{
        let check=await serialize(()=>handle({op:'status'}));
        if(check.disconnected){await chrome.alarms.clear(alarm);return;}
        if(!check?.ok||check.state?.locked)return;
        const rows=(check.state?.accounts||[]).slice().sort((a,b)=>Number(!!b.active)-Number(!!a.active));
        if(check.state.capabilities?.fastRefresh&&rows.length){
            if(epoch!==generation||check.state.busy||!check.state.settings.monitor||check.state.refreshing)return;
            check=await serialize(()=>epoch===generation?handle({op:'startrefresh',automatic:true}):{});
            while(epoch===generation&&check?.ok&&check.state.refreshing&&!check.state.locked){
                await new Promise(resolve=>setTimeout(resolve,350));
                check=await serialize(()=>epoch===generation?handle({op:'status'}):{});
            }
            if(!check?.ok||check.state?.locked)return;
        }else for(const row of rows){
            if(epoch!==generation||check.state?.busy||!check.state?.settings.monitor)return;
            const auto=check.state?.version?.startsWith('0.1.')?{}:{automatic:true};
            check=await serialize(()=>epoch===generation?handle({op:'refresh',id:row.id,...auto}):{});
            if(!check?.ok||check.state?.locked)return;
        }
        if(epoch===generation&&check.state?.settings?.autoSwitch){
            await serialize(()=>epoch===generation?switchOnExhaustion(check.state):null);
        }
    }finally{pollRunning=false;}
}
chrome.alarms.onAlarm.addListener(a=>{
    if(a.name===alarm)scheduledChecks().catch(()=>{});
    else if(a.name===lockAlarm)restore();
});
function restore(){
    serialize(()=>handle({op:'status'})).catch(()=>{});
}
chrome.runtime.onStartup.addListener(restore);
chrome.runtime.onInstalled.addListener(restore);

let wasLocked=false, companion=null, companionPaused=false,companionPending=null;
let lastAutomatic=0,updating=null,updateChecked=false;
function authorizedPage(sender){
    if(sender.id!==chrome.runtime.id||!sender.url)return false;
    const base=chrome.runtime.getURL('popup.html');
    if(sender.url===base||sender.url===chrome.runtime.getURL('side.html'))return true;
    if(!sender.url.startsWith(base+'?'))return false;
    try {
        const u=new URL(sender.url), params=u.searchParams;
        // Chrome may keep the original document URL after replaceState.
        // Accept only a dashboard detail jump with one generated local id.
        const jump=u.search==='?view=dashboard'&&/^#(personalize|detail)\/[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}$/i.test(u.hash);
        return (!u.hash||jump) && ['side','dashboard'].includes(params.get('view')) &&
            [...params.keys()].every(k=>k==='view'||k==='slot') &&
            params.getAll('view').length===1&&params.getAll('slot').length<=1 &&
            (!params.has('slot')||['1','2','3','smart'].includes(params.get('slot')));
    } catch{return false;}
}
async function dashboard(slot,page,id){
    const valid=['personalize','detail'].includes(page)&&typeof id==='string'&&
        /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(id);
    const url=chrome.runtime.getURL('popup.html')+'?view=dashboard'+
        (slot?'&slot='+encodeURIComponent(slot):valid?'#'+page+'/'+id:'');
    await chrome.tabs.create({url,active:true});
}
function endCompanion(){
    if(companion){const c=companion;companion=null;companionPending=null;c.disconnect();}
}
function syncCompanion(state){
    if(state.locked||state.platform!=='windows'||companionPaused||
        !(state.settings?.widget||state.settings?.tray||!state.settings?.privacy&&state.accounts.some(a=>a.active&&a.provider==='codex'&&a.style?.overlay&&a.style?.intensity!==0))){
        endCompanion();return;
    }
    if(!companion)startCompanion().catch(()=>{});
}
function startCompanion(){
    if(companion)return companionPending??Promise.resolve();
    const c=chrome.runtime.connectNative(HOST);
    companion=c;
    companionPending=new Promise((resolve,reject)=>{
        const timer=setTimeout(()=>{if(c===companion)endCompanion();reject(Error());},13000);
        c.onDisconnect.addListener(()=>{
            void chrome.runtime.lastError;
            if(c===companion){companion=null;companionPending=null;}
            clearTimeout(timer);reject(Error());
        });
        c.onMessage.addListener(m=>{
            if(c!==companion)return;
            if(m?.event){
                switch(m.event){
                    case 'dashboard': dashboard().catch(()=>{});break;
                    case 'lock': generation++;serialize(()=>handle({op:'security',action:'lock',confirmed:true})).catch(()=>{});break;
                    case 'refresh': generation++;serialize(()=>handle({op:'refresh'})).catch(()=>{});break;
                    case 'stop': companionPaused=true;endCompanion();break;
                }
            }else{
                clearTimeout(timer);
                if(!m?.ok){reject(Error());endCompanion();}else resolve();
            }
        });
        c.postMessage({op:'companion',action:'start'});
    });
    return companionPending;
}
async function tell(id,message){
    if(await chrome.permissions.contains({permissions:['notifications']}))
        await chrome.notifications.create(id,{type:'basic',iconUrl:'icons/128.png',title:'Codex and Antigravity Account Switcher',message});
}
async function switchOnExhaustion(state){
    if(!state.settings.autoSwitch||!state.settings.monitor||state.busy||state.locked||Date.now()-lastAutomatic<900000)return;
    const current=state.accounts.find(a=>a.active&&a.provider==='codex');
    if(health(current)!=='exhausted')return;
    const target=rankAccounts(state.accounts)[0];
    if(!target)return;
    lastAutomatic=Date.now();
    const result=await handle({op:'switch',id:target.id,force:false,verify:true,confirmed:true,automatic:true});
    await tell('as-auto',result?.ok?'Switched after the current allowance reached zero. Review the Activity log.':
        'Automatic switching stopped. Check the current profile in Account Switcher.');
}
chrome.commands?.onCommand.addListener(command=>{
    const slot=command.match(/^switch-(smart|[123])$/)?.[1];if(!slot)return;
    generation++;
    serialize(async()=>{
        const r=await handle({op:'status'});
        if(!r?.ok||r.state.locked||r.state.busy||r.state.settings.privacy||!r.state.settings.quick)return dashboard(slot);
        const ordered=rankAccounts(r.state.accounts);
        const profile=slot==='smart'?ordered[0]:ordered.find(a=>a.style?.slot===Number(slot));
        if(!profile)return dashboard(slot);
        const reply=await handle({op:'switch',id:profile.id,confirmed:true,force:false,verify:true});
        if(!reply?.ok)return dashboard();
        await tell('as-shortcut','The selected Codex login is active. Check the Activity log for verification.');
    }).catch(()=>{});
});
function isHosted(){
    return installer.startsWith('https://')&&typeof installerSha256==='string'&&/^[a-f0-9]{64}$/.test(installerSha256);
}
// Chrome returns a download id when a save starts. Do not mark it ready
// until Chrome reports the final state, including a rapid cache hit.
function waitForSavedDownload(id){
    return new Promise((resolve,reject)=>{
        let done=false;
        const finish=state=>{
            if(done||!['interrupted','complete'].includes(state))return;
            done=true;
            clearTimeout(timer);
            chrome.downloads.onChanged.removeListener(changed);
            chrome.downloads.onErased.removeListener(erased);
            if(state==='complete')resolve();else reject(Error());
        };
        const changed=delta=>{if(delta.id===id)finish(delta.state?.current);};
        const erased=target=>{if(target===id)finish('interrupted');};
        const timer=setTimeout(()=>finish('interrupted'),120000);
        chrome.downloads.onChanged.addListener(changed);
        chrome.downloads.onErased.addListener(erased);
        chrome.downloads.search({id}).then(rows=>finish(rows[0]?.state),()=>finish('interrupted'));
    });
}
// A hosted build pins the exact paired file in packaged code. Never install
// automatically, execute a download, follow a redirect, or trust a web page.
async function queueUpdate(manual=false){
    if(!isHosted())throw Error();
    if(updating)return updating;
    if(updateChecked&&!manual)return;
    updating=(async()=>{
        if(!(await chrome.permissions.contains({permissions:['downloads']})))throw Error();
        if(!manual&&chrome.storage?.local){
            const old=await chrome.storage.local.get('verifiedConnector');
            if(old.verifiedConnector===installerSha256){updateChecked=true;return;}
        }
        const u=new URL(installer);
        if(u.username||u.password||u.hash||u.search||!u.pathname.endsWith('/Account-Switch-Setup.exe'))throw Error();
        const response=await fetch(installer,{credentials:'omit',redirect:'error',cache:'no-store',referrerPolicy:'no-referrer'});
        if(!response.ok||!response.body)throw Error();
        const reader=response.body.getReader(),chunks=[];let size=0;
        while(true){
            const {value,done}=await reader.read();if(done)break;
            size+=value.byteLength;
            if(size>16*1024*1024){await reader.cancel();throw Error();}
            chunks.push(value);
        }
        const bytes=new Uint8Array(size);
        let at=0;for(const chunk of chunks){bytes.set(chunk,at);at+=chunk.byteLength;}
        const digest=Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256',bytes)),v=>v.toString(16).padStart(2,'0')).join('');
        if(digest!==installerSha256||bytes[0]!==77||bytes[1]!==90)throw Error();
        let raw='';for(let i=0;i<size;i+=16384)raw+=String.fromCharCode(...bytes.subarray(i,i+16384));
        const id=await chrome.downloads.download({url:'data:application/octet-stream;base64,'+btoa(raw),filename:'Account-Switch-Setup.exe',conflictAction:'uniquify',saveAs:manual});
        if(!Number.isInteger(id))throw Error();
        await waitForSavedDownload(id);
        updateChecked=true;
        if(chrome.storage?.local)await chrome.storage.local.set({verifiedConnector:installerSha256});
        if(!manual)await tell('as-update','The verified connector update is ready. Open the saved setup file to approve the update.');
    })();
    try{return await updating;}finally{updating=null;}
}
