// Node 20+, no network or installed connector. Exercise the actual worker with
// a deterministic Chrome event source, a fake port and synthetic quota data.
const {strict:assert}=require("node:assert");
const {readFileSync}=require("node:fs");
const vm=require("node:vm");
const path=require("node:path");
function event(){
    const listeners=new Set();
    return {
        addListener:fn=>listeners.add(fn),
        removeListener:fn=>listeners.delete(fn),
        emit(...args){return [...listeners].map(fn=>fn(...args))[0];}
    }
}
const here="chrome-extension://abc/popup.html";
const events={onMessage:event(),onStartup:event(),onInstalled:event()};
const command=event();
let scheduled, lockSchedule, badge, permission=false;
const calls=[], notifications=[], downloads=[];
const state={accounts:[],version:"0.1.0",settings:{window:"five",low:15,badge:true,monitor:true,updates:true}};
let hold;
const mock={
    commands:{onCommand:command},
    runtime:{...events,id:"abc",getURL:part=>'chrome-extension://abc/'+part,getPlatformInfo:async()=>({os:"win",arch:"x86-64"}),
        connectNative(name){
            assert.equal(name,"com.accountswitch.connector");
            const onMessage=event(),onDisconnect=event();
            return {onMessage,onDisconnect,disconnect(){onDisconnect.emit()},postMessage(req){
                calls.push(req);
                const send=()=>onMessage.emit({ok:true,state:structuredClone(state)});
                if(hold&&req.op==="refresh")hold(send);
                else queueMicrotask(send);
            }};
        }
    },
    action:{setBadgeText:async({text})=>badge=text,setBadgeBackgroundColor:async()=>{}},
    alarms:{onAlarm:event(),create:async(name,opts)=>{if(name.endsWith('-lock'))lockSchedule=opts;else scheduled=opts;},
        clear:async(name)=>{if(name.endsWith('-lock'))lockSchedule=null;else scheduled=null;},get:async(name)=>name.endsWith('-lock')?lockSchedule:scheduled},
    notifications:{getAll:async()=>({}),create:async(id,details)=>notifications.push({id,details})},
    permissions:{contains:async()=>permission},
    tabs:{create:async({url})=>downloads.push(url)}
};
const installer="https://example.test/Account-Switch-Setup.exe";
const file=readFileSync(path.join(__dirname,"../extension/background.js"),"utf8");
const scheduledDelays=[];
const context=vm.createContext({chrome:mock,URL,setTimeout:(...args)=>{scheduledDelays.push(args[1]);return setTimeout(...args).unref()},clearTimeout,installer,expectedConnector:"0.1.0"});
const alg=readFileSync(path.join(__dirname,"../extension/insights.js"),"utf8").replaceAll("export function ","function ");
vm.runInContext(alg+"\n"+file.replace(/^import .*;$/gm,""),context);
const from={id:"abc",url:here};
const send=request=>new Promise(resolve=>assert.equal(events.onMessage.emit(request,from,resolve),true));
(async()=>{
    for(const sender of [{...from,id:"bad"},{...from,url:here+"?demo=1"},{...from,url:"https://example.test"}]){
        assert.equal(events.onMessage.emit({op:"register"},sender,()=>assert.fail()),false);
    }
    assert.equal(calls.length,0);
    assert.equal((await send({op:"shell"})).ok,false);
    assert.equal((await send({op:"status"})).ok,true);
    assert.equal(badge,""); assert.equal(scheduled,undefined);
    assert.equal(scheduledDelays.at(-1),12000);
    state.settings.keepReaders=true;
    assert.equal((await send({op:'waitrefresh',seen:0})).ok,true);
    assert.equal(scheduledDelays.at(-1),62000);
    state.security={pin:true};
    await send({op:'status'});
    assert.equal(scheduledDelays.at(-1),12000);
    delete state.security;
    delete state.settings.keepReaders;
    state.accounts=[{id:"second",provider:"codex"},{id:"first",provider:"codex",active:true,usage:{weekly:0}}];
    await send({op:"refresh"});
    assert.equal(scheduled.periodInMinutes,5); assert.equal(badge,"0%"); assert.equal(notifications.length,0);
    state.settings.autoReset=true;
    permission=true;
    await send({op:"refresh"});await send({op:"refresh"});
    assert.equal(notifications.length,1);assert.equal(scheduled.periodInMinutes,1);
    state.accounts[1].usage={thirty:66};
    await send({op:"status"}); assert.equal(badge,"66%");
    state.accounts[1].usage.five=84;
    await send({op:"status"});assert.equal(badge,"84%");
    await context.scheduledChecks();
    assert.deepEqual(calls.slice(-2).map(x=>x.id),["first","second"]);
    let finish;
    const arrived=new Promise(resolve=>{hold=resume=>{finish=resume;resolve()};});
    const pending=context.scheduledChecks();
    await arrived;
    const foreground=send({op:"pin",id:"first",pinned:true});
    finish(); hold=null;
    await Promise.all([pending,foreground]);
    assert.deepEqual(calls.slice(-3).map(x=>x.op),["status","refresh","pin"]);
    state.settings.monitor=false;
    await send({op:"status"});assert.equal(scheduled,null);
    await send({op:"update"});assert.equal(downloads.length,0);
    state.version="0.0.9";
    assert.equal((await send({op:"status"})).state.updateAvailable,true);
    await send({op:"update",url:"https://untrusted.invalid/"});
    assert.deepEqual(downloads,[installer]);
    state.version='0.2.0';
    state.settings.monitor=true;
    state.settings.autoReset=false;
    state.settings.quick=false;
    state.settings.autoSwitch=true;
    const now=Date.now(), stamp=new Date(now).toISOString();
    const resetFive=new Date(now+3600e3).toISOString();
    state.accounts=[
        {id:'live',provider:'codex',active:true,updatedAt:stamp,usage:{five:0,weekly:21,resetFive}},
        {id:'recommended',provider:'codex',style:{slot:1},updatedAt:stamp,usage:{five:75,weekly:89,resetFive}},
        {id:'short',provider:'codex',updatedAt:stamp,usage:{five:95,weekly:10,resetFive}},
        {id:'old',provider:'codex',updatedAt:'2000-01-01',usage:{five:100,weekly:100}},
        {id:'free',provider:'codex',updatedAt:stamp,usage:{thirty:5}}
    ];
    await context.scheduledChecks();
    const swaps=()=>calls.filter(r=>r.op==='switch');
    assert.equal(swaps().length,1);assert.equal(swaps()[0].id,'recommended');
    assert.equal(swaps()[0].force,false);assert.equal(swaps()[0].automatic,true);
    await context.scheduledChecks();assert.equal(swaps().length,1);
    assert.equal((await send({op:'switch',automatic:true,id:'old'})).ok,false);
    command.emit("switch-1");await new Promise(r=>setTimeout(r,20));
    assert.match(downloads.at(-1),/view=dashboard&slot=1$/);
    assert.equal(swaps().length,1);
    state.settings.quick=true;
    command.emit("switch-smart");await new Promise(r=>setTimeout(r,20));
    assert.equal(swaps().length,2);assert.equal(swaps().at(-1).force,false);
    assert.equal(swaps().at(-1).id,"recommended");
    assert.equal(context.authorizedPage({id:'abc',url:here+'?view=dashboard&slot=2'}),true);
    assert.equal(context.authorizedPage({id:'abc',url:here+'?view=dashboard&other=bad'}),false);
    assert.equal(context.authorizedPage({id:'abc',url:here+'?view=dashboard&slot=2&slot=3'}),false);
    const uuid="01234567-89ab-cdef-0123-456789abcdef";
    assert.equal(context.authorizedPage({...from,url:here+'?view=dashboard#detail/'+uuid}),true);
    assert.equal(context.authorizedPage({...from,url:here+'?view=dashboard#personalize/'+uuid}),true);
    for(const rejected of ['?view=dashboard#detail/bad','?demo=1#detail/'+uuid,'?view=dashboard&slot=1#detail/'+uuid,'?view=side#detail/'+uuid,'?view=dashboard#bad/'+uuid])
        assert.equal(context.authorizedPage({...from,url:here+rejected}),false);
    assert.equal((await send({op:"dashboard",page:"personalize",id:uuid})).ok,true);
    assert.equal(downloads.at(-1),here+"?view=dashboard#personalize/"+uuid);
    await send({op:"dashboard",page:"detail",id:uuid+"?bad"});
    assert.equal(downloads.at(-1),here+"?view=dashboard");
    state.settings.privacy=true;
    command.emit("switch-1");await new Promise(r=>setTimeout(r,20));
    assert.equal(swaps().length,2);
    state.security={pin:true,lockAt:Date.now()+60000};
    await send({op:"status"});
    assert.equal(lockSchedule.when,state.security.lockAt);
    state.locked=true;state.log=["must never be displayed"];
    const locked=await send({op:"status"});
    assert.equal(locked.state.accounts.length,0);
    assert.equal(locked.state.log.length,0);
    assert.equal(badge,"");
    assert.equal(scheduled,null);assert.equal(lockSchedule,null);
    console.log("PASS locked-state scrubbing, independent idle alarm, dashboard jump and private shortcuts");
    console.log("PASS automatic zero-only switch, cooldown, no force, shortcut consent, preference and URL validation");
    console.log("PASS worker sender restrictions, safe downloads, badge, notifications, monitoring and switch priority");
})().catch(e=>{console.error(e);process.exitCode=1});
