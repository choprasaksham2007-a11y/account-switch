import {setLanguage,t} from './locale.js';
import {demoState,simulate} from './demo.js';
import {installer} from './release.js';
import {rankAccounts,health,visibleHealth,freshSubscription} from './insights.js';
import {photoLibrary,personalizePage,validAccent} from './photos.js';
import {countdownText,countdownNode,trendViews} from './trends.js';
import {vaultViews} from './vault.js';

const root=document.querySelector('#app'), dialog=document.querySelector('#dialog');
const message=document.querySelector('#message');
const defaults={
    language:'system', theme:'system', rows:5, showFive:true, badge:true, window:'five',
    low:0, autoReset:false, monitor:true, updates:true
};
const nextDefaults={layout:'comfortable',privacy:false,blur:0,glass:0,quick:false,autoSwitch:false,
    tray:false,widget:false,restoreProject:false,autoUpdate:false};
// The packaged desktop apps provide their own bridge.
const desktop=typeof globalThis.accountSwitchDesktop?.sendMessage==='function';
const extension=desktop?globalThis.accountSwitchDesktop:globalThis.chrome?.runtime;
const onMac=/^(mac|macos)/i.test(navigator.userAgentData?.platform || navigator.platform || '');
const opts=new URLSearchParams(location.search);
const modeView=desktop?'dashboard':opts.get('view');
const sideMode=!desktop&&(modeView==='side'||location.pathname.endsWith('/side.html'));
let shortcut=desktop?null:opts.get('slot');
const dashboardTarget=()=>!desktop&&modeView==='dashboard'&&location.hash.match(/^#(personalize|detail)\/([0-9a-f]{8}-(?:[0-9a-f]{4}-){3}[0-9a-f]{12})$/i);
let target=dashboardTarget();
if(shortcut||location.hash){
    opts.delete('slot');
    try{history.replaceState(null,'',location.pathname+(opts.size?'?'+opts.toString():''));}catch{}
}
const large=matchMedia('(min-width:780px)');
const wide=()=>large.matches&&!sideMode;
const featureSet=()=>!!(state&&(demo||/^(?:[1-9]\d*\.\d+|0\.(?:[2-9]|[1-9]\d+))\./.test(state.version||'')));
const macBuild=()=>state?.platform==='macos'||((!state||demo)&&onMac);
const windowsBuild=()=>!!(featureSet()&&((demo&&!macBuild())||state?.platform==='windows'));
const nativeDesktop=()=>desktop&&!!state?.capabilities?.nativeDesktop;
const canLaunch=()=>windowsBuild()||macBuild()&&!!state?.capabilities?.billing;
const billingAvailable=()=>!!state?.capabilities?.billing;
const hasUpdate=()=>!!(state?.updateAvailable||nativeDesktop()&&state.release?.newer);
const providers={codex:'Codex',antigravity:'Antigravity'};
let demo=new URLSearchParams(location.search).get('demo')==='1';
const isolatedDemo=desktop&&demo;
let state=demo?demoState({...defaults,...nextDefaults},desktop):null;
let groupFilter='',recentHistory=null,historyToken=0,sessionGeneration=0;
let auxLoading=false,switchFlash=false;
const chartSettings={id:'',window:'five',scale:'day'};
const library=photoLibrary(()=>state,()=>demo,readImage);
const channel=!desktop&&extension?.id&&'BroadcastChannel' in globalThis?new BroadcastChannel('as-refresh-view'):null;
let page='home', accountId='', originPage='home', query='', scroll=0, listPage=0, setupStarted=false;
let pending=false, visibleError='', visibleNotice='', timer, toastTimer, dragFrom=null, mode='codex';
const prefs=()=>({...defaults,...featureSet()&&nextDefaults,...state?.settings});
const accounts=()=>state?.accounts||[];
const getAccount=id=>accounts().find(a=>a.id===id);
const title=a=>prefs().privacy?t('masked')+' '+(accounts().findIndex(x=>x.id===a.id)+1):a.style?.label?.trim()||a.note?.trim()||a.name||a.email||providers[a.provider];
// A fresh null date means the latest snapshot has no expiry to display.
const validUntil=a=>a.usage?.validUntil===undefined?a.validUntil:a.usage.validUntil;
const snapshotAt=a=>a.usage?.subscriptionCheckedAt??a.snapshotCheckedAt;
const billingOn=()=>billingAvailable()&&prefs().liveBilling===true;
const subscription=a=>a.provider==='codex'&&billingOn()&&a.subscriptionError!=='mismatch'&&
    typeof a.subscription?.active==='boolean'?a.subscription:null;
const planFor=a=>subscription(a)?.plan||a.usage?.plan||a.plan;
const providerName=a=>providers[a.provider]||a.provider;
const activeFor=p=>accounts().find(a=>a.provider===p && a.active);
const sameGroup=a=>accounts().filter(b=>b.provider===a.provider);
const pct=n=>Number.isFinite(n)?Math.round(Math.min(100,Math.max(0,n)))+'%':'—';

function date(value,kind='full'){
    if(!value)return '—';
    const d=new Date(value);
    if(!Number.isFinite(+d))return '—';
    const format={};
    if(kind!=='time') Object.assign(format,{month:'short',day:'numeric'});
    if(kind==='date')format.year='numeric';
    else Object.assign(format,{hour:'2-digit',minute:'2-digit',hourCycle:'h23'});
    return new Intl.DateTimeFormat(document.documentElement.lang,format).format(d);
}

// Strings are text nodes. Profile labels, errors and log entries are never markup.
function el(tag,cls,...children){
    const node=document.createElement(tag);
    if(cls)node.className=cls;
    node.append(...children.filter(c=>c!==false&&c!==undefined&&c!==null));
    return node;
}
const div=(cls,...children)=>el('div',cls,...children);
const span=(cls,...children)=>el('span',cls,...children);
const para=(text,cls='hint')=>el('p',cls,text);
function clip(text,cls=''){
    const element=span('clip '+cls,text);
    element.title=text||'';
    return element;
}
function icon(name){
    const node=document.createElementNS('http://www.w3.org/2000/svg','svg');
    node.setAttribute('class','i icon-'+name);
    node.setAttribute('aria-hidden','true');
    const use=document.createElementNS(node.namespaceURI,'use');
    use.setAttribute('href','symbols.svg#'+name);
    node.append(use);
    return node;
}
function img(src,width,height){
    const node=el('img');
    Object.assign(node,{src,alt:'',width,height});
    return node;
}
function button(label,click,symbol='',cls='',small=false){
    const node=el('button',cls+(small?' icon-button':''),symbol&&icon(symbol),!small&&label);
    node.type='button';
    if(small){
        node.title=label;
        node.setAttribute('aria-label',label);
    }
    node.onclick=click;
    return node;
}
const tool=(key,click,symbol,cls='')=>button(t(key),click,symbol,cls,true);
function titleRow(text,goBack){
    const expand=!demo&&featureSet()&&document.documentElement.dataset.view==='popup'&&
        ['detail','personalize'].includes(page)&&getAccount(accountId);
    const inTab=()=>{
        const open=()=>route('dashboard',{page,id:accountId});
        if(!root.querySelector('.pane[data-edited=true]'))return open();
        confirmAction({heading:t('openDashboard'),body:t('discardChanges'),accept:t('openDashboard'),confirm:open});
    };
    return el('header','page-title',tool('back',goBack,'back'),el('h1','grow',text),demoBadge(),
        expand&&tool('openDashboard',inTab,'expand','open-board'),
        state?.security?.pin&&tool('lock',lockNow,'lock'));
}
function demoBadge(){
    if(!demo)return null;
    const badge=button(t('demo'),exitDemo,'close','demo-badge');
    badge.title=t('exitDemo');
    badge.setAttribute('aria-label',badge.title);
    return badge;
}
const projectName='Codex and Antigravity Account Switcher';
function productTitle(className=''){
    const label=span('product-title '+className,
        span('product-scope','Codex and Antigravity '),span('product-name','Account Switcher'));
    label.title=projectName+(desktop?' · '+(macBuild()?'macOS':'Windows'):'');
    return label;
}
function workspaceNav(){
    const open=destination=>{
        if(page===destination)return;
        if(root.querySelector('.pane[data-edited=true]')){
            return confirmAction({heading:t('discard'),body:t('discardDraft'),accept:t('discard'),
                danger:true,confirm:()=>go(destination)});
        }
        go(destination);
    };
    const link=(route,label,symbol)=>{
        const node=button('',()=>open(route),symbol,'nav-item');
        node.append(span('nav-label',t(label)));
        node.title=t(label);
        node.setAttribute('aria-label',t(label));
        if(route===page){
            node.classList.add('current');
            node.setAttribute('aria-current','page');
        }
        if(route==='settings'&&hasUpdate())node.classList.add('new');
        return node;
    };
    return el('nav','workspace-nav',
        div('wordmark',img('icons/128.png',36,36),productTitle('nav-label')),
        div('nav-group',link('home','accounts','group'),link('usage','insights','chart'),
            link('calendar','calendar','calendar'),link('smart','smart','spark')),
        div('nav-group',link('manage','manage','controls'),link('log','log','log')),
        div('nav-group nav-tail',link('guide','getStarted','info'),link('settings','settings','settings')));
}
function brandHeader(controls=true){
    const upgraded=controls&&featureSet();
    const board=upgraded&&wide();
    const privacy=upgraded&&tool(prefs().privacy?'showIdentity':'privacy',()=>change('privacy',!prefs().privacy),prefs().privacy?'hidden':'eye','privacy-toggle');
    return el('header','brand'+(board?' main-title':''),
        !board&&img('icons/128.png',30,30),el('h1','grow',board?t('accounts'):productTitle()),demoBadge(),
        !desktop&&board&&!demo&&tool('sidePanel',()=>route('openside'),'panel'),
        !desktop&&upgraded&&!board&&!demo&&tool('openDashboard',()=>route('dashboard'),'expand','open-board'),
        privacy,controls&&tool('refresh',()=>send('refresh'),'refresh'),
        controls&&!board&&tool('settings',()=>go('settings'),'settings',hasUpdate()?'new':''),
        controls&&state?.security?.pin&&tool('lock',lockNow,'lock'),
        board&&accounts().length>0&&button(t('add'),()=>go('add'),'plus','primary'));
}
function alertBox(text,kind='error'){
    return div('alert '+kind,icon(kind==='error'?'warning':'info'),span('grow',text));
}
function toast(text){
    clearTimeout(toastTimer);
    message.replaceChildren();
    if(!text)return;
    message.append(span('toast',text));
    toastTimer=setTimeout(()=>message.replaceChildren(),3500);
}
function setPending(op){
    pending=Boolean(op);
    root.inert=pending;
    root.setAttribute('aria-busy',String(pending));
    root.classList.toggle('waiting',pending);
    if(pending){
        clearTimeout(toastTimer);
        message.replaceChildren(span('toast',span('spinner'),t(op==='switch'?'switching':'loading')));
    }else if(message.querySelector('.spinner')) message.replaceChildren();
}
let cancelSwitchDelay=null;
function leaveDialog(){
    cancelSwitchDelay?.();
    if(dialog.open)dialog.close();
    dialog.replaceChildren();
}
function route(op,args={}){
    if(demo){toast(t('actionOnly'));return;}
    transport({op,...args}).then(r=>{if(!r.ok)toast(r.error||t('failed'));}).catch(()=>toast(t('failed')));
}
function lockNow(){return send('security',{action:'lock',confirmed:true},'home');}
function go(next){
    leaveDialog();
    visibleError='';visibleNotice='';
    if(next!=='home'&&page==='home') scroll=document.querySelector('.dashboard')?.scrollTop||0;
    page=next;
    draw();
}
function detail(a){
    originPage=page;
    accountId=a.id;
    go('detail');
}
function enterDemo(){
    clearTimeout(timer);
    demo=true;sampleSwitchPrefs={};
    clearPrivate();
    const {theme,language}=prefs();
    state=demoState({...defaults,...nextDefaults,...desktop&&{theme,language}},desktop);
    query='';scroll=0;listPage=0;
    go('home');
}
function exitDemo(){
    // A dedicated --demo process must never open the user's account store.
    if(isolatedDemo){extension.closeDemo();return;}
    leaveDialog();clearPrivate();
    if(!desktop&&location.search){
        location.replace(location.pathname);
        return;
    }
    if(!extension){enterDemo();return;}
    demo=false;state=null;
    query='';scroll=0;listPage=0;setupStarted=false;
    if(desktop){page='home';root.replaceChildren();}
    else go('home');
    send('status');
}
function poll(){
    clearTimeout(timer);
    if(!demo&&(state?.busy==='login'||(!state&&setupStarted)))timer=setTimeout(()=>{
        if(pending||dialog.open)return poll();
        send('status',{},null,true);
    },1800);
}
function clearPrivate(){
    sessionGeneration++;historyToken++;recentHistory=null;auxLoading=false;groupFilter='';query='';accountId='';
    originPage='home';dragFrom=null;scroll=0;listPage=0;chartSettings.id='';library.invalidate();leaveDialog();toast('');
}
async function transport(request){
    if(demo)return simulate(state,request);
    if(!extension?.sendMessage)return {ok:false,disconnected:true,error:t('offline')};
    return await extension.sendMessage(request);
}
async function readImage(request){
    const generation=sessionGeneration;
    const response=await transport(request);
    if(generation!==sessionGeneration||demo)return null;
    if(response?.state?.locked||response?.state?.security?.locked){
        setLocked(response.state);setPending('');draw();
        return null;
    }
    return response;
}
function setLocked(data){
    clearPrivate();
    target=null;
    state={version:data.version,platform:data.platform,locked:true,security:{...data.security,locked:true}};
    page='home';visibleError='';visibleNotice='';
}
async function refreshPrivate(){
    if(demo||!state||pending||manualRefresh||state.busy)return;
    const generation=sessionGeneration;
    try{
        const answer=await transport({op:'status'});
        if(generation!==sessionGeneration||pending||demo)return;
        if(answer?.state?.locked||answer?.state?.security?.locked){
            if(!state.locked){setLocked(answer.state);draw();}
            return;
        }
        if(!answer?.ok||!answer.state){
            if(state.security?.pin){setLocked(state);draw();}
            return;
        }
        const privateChange=!!answer.state.settings?.privacy!==!!state.settings?.privacy;
        const mustUpdate=state.locked||privateChange||!answer.state.security?.pin&&state.security?.pin;
        if(mustUpdate){clearPrivate();page='home';}
        if(mustUpdate||(!dialog.open&&['home','usage','calendar','smart'].includes(page)&&
           !document.activeElement?.matches('input,select')&&JSON.stringify(answer.state)!==JSON.stringify(state))){
            state=answer.state;
            historyToken++;recentHistory=null;auxLoading=false;library.invalidate();draw();
        }
    }catch{
        if(state?.security?.pin&&generation===sessionGeneration&&!demo&&!pending){setLocked(state);draw();}
    }
}
async function loadHistory(){
    if(!state||!featureSet()||recentHistory!==null||auxLoading||state.locked)return;
    const token=historyToken;
    auxLoading=true;
    try{
        const reply=await transport({op:'history'});
        if(token!==historyToken||state?.locked||!state)return;
        if(reply?.state?.locked||reply?.state?.security?.locked){setLocked(reply.state);draw();return;}
        recentHistory=reply?.state?.history||{samples:[],switches:[]};
        if(!reply?.ok&&page==='usage')visibleError=reply?.error||t('failed');
    }catch{
        if(token===historyToken)recentHistory={samples:[],switches:[]};
    }finally{
        if(token===historyToken){
            auxLoading=false;
            if(page==='usage'&&!pending&&!dialog.open)draw();
            else if(page==='home'&&!pending)root.querySelector('.side-summary')?.replaceWith(trendViews(context()).side());
        }
    }
}
// A quota check must not hold the whole application inert. Only replace
// read-only views, and never replace an editor, menu, open dialog or typed text.
let manualRefresh=0, refreshSerial=0;
async function refreshUsage(fields){
    if(manualRefresh||pending||demo||state?.locked)return;
    const serial=++refreshSerial;
    manualRefresh=serial;
    const generation=sessionGeneration;
    const alive=()=>manualRefresh===serial&&generation===sessionGeneration&&!demo;
    let last=-1;
    const update=(n,total)=>{
        clearTimeout(toastTimer);
        message.replaceChildren(span('toast',span('spinner'),t('refresh')+' · '+n+'/'+total));
    };
    try{
        if(!accounts().length)return;
        visibleError='';visibleNotice='';
        update(0,fields.id?1:accounts().length);
        let response=await transport({op:'startrefresh',...fields});
        while(alive()){
            if(!response?.ok||!response.state){
                if(state?.security?.pin){setLocked(state);draw();}
                else toast(response?.error||t('failed'));
                return;
            }
            const incoming=response.state;
            if(incoming.locked||incoming.security?.locked){setLocked(incoming);draw();return;}
            const progress=incoming.refreshing;
            if(!pending&&!dialog.open&&(!progress||last!==progress.done)){
                const renderNow=['home','usage','calendar','smart','detail'].includes(page)&&
                    !root.querySelector('[data-edited="true"]')&&!document.activeElement?.matches('input,select,textarea');
                if(!progress){
                    recentHistory=null;historyToken++;auxLoading=false;
                }
                if(renderNow){
                    const pane=root.querySelector('.pane'), pos=pane?.scrollTop||0;
                    state=incoming;draw();
                    const after=root.querySelector('.pane');
                    if(after)after.scrollTop=pos;
                }else if(!progress&&state?.accounts){
                    // Do not discard a note or a draft picture on completion.
                    for(const row of state.accounts){
                        const fresh=incoming.accounts?.find(x=>x.id===row.id);
                        if(fresh)for(const key of ['usage','updatedAt','error','subscription','subscriptionError'])
                            row[key]=fresh[key];
                    }
                }
            }
            if(!progress){
                channel?.postMessage({event:'changed'});
                const ms=incoming.refreshStats?.elapsedMs;
                const seconds=Number.isFinite(ms)?' · '+new Intl.NumberFormat(document.documentElement.lang,
                    {style:'unit',unit:'second',unitDisplay:'short',maximumFractionDigits:2}).format(ms/1000):'';
                const count=incoming.refreshStats?.finished;
                const failed=incoming.accounts?.filter(a=>(!fields.id||fields.id===a.id)&&a.error).length||0;
                if(!pending)toast(t('refresh')+' · '+(failed?t('failed'):(count??accounts().length)+' ✓')+seconds);
                return;
            }
            if(progress.done!==last) update(progress.done,progress.total);
            last=progress.done;
            if(incoming.capabilities?.waitRefresh){
                response=await transport({op:'waitrefresh',seen:progress.done});
            }else{
                await new Promise(resolve=>setTimeout(resolve,progress.elapsedMs>4000?350:120));
                if(!alive())return;
                response=await transport({op:'status'});
            }
        }
    }catch{if(alive())toast(t('failed'));}
    finally{
        if(manualRefresh===serial){
            manualRefresh=0;
            if(!pending && message.querySelector('.spinner'))message.replaceChildren();
        }
    }
}
async function send(op,fields={},next=null,quiet=false){
    if(pending)return;
    if(op==='refresh'&&!demo&&state?.capabilities?.fastRefresh)return refreshUsage(fields);
    if(manualRefresh && op!=='status'){manualRefresh=0;message.replaceChildren();}
    clearTimeout(timer);
    const lastScroll=document.querySelector('.pane')?.scrollTop||0;
    const changePageSize=op==='settings'&&fields.settings.rows!==prefs().rows;
    const request={op,...fields};
    const requestedAt=performance.now();
    const wasLogin=state?.busy==='login';
    leaveDialog();
    if(quiet)pending=true;
    else {visibleError='';visibleNotice='';setPending(op);}
    try{
        const generation=sessionGeneration;
        const response=await transport(request);
        if(generation!==sessionGeneration)return;
        if(response?.state?.locked||response?.state?.security?.locked){
            setLocked(response.state);
            if(response?.error)visibleError=response.error;return;
        }
        if(!response?.ok){
            const disconnected=response?.disconnected;
            if(disconnected){
                clearPrivate();state=null;page='home';
                if(op==='status'&&quiet)return;
            }
            // The normal first-run screen explains how to install the missing host.
            if(!(disconnected&&op==='status'&&root.querySelector('.boot'))){
                if(op==='subscription')visibleError=billingError(response?.error);
                else if(op==='checkrelease'||op==='openrelease')visibleError=t('releaseFailed');
                else if(op==='startup')visibleError=t('startupFailed');
                else visibleError=response?.error||t('failed');
            }
        }else{
            visibleError='';
            if(op==='wipe'&&!demo){
                try{localStorage.removeItem(switchPrefsKey);}catch{visibleNotice=t(desktop?'savePreferenceError':'switchPreferenceError');}
            }
            if(response.downloaded){
                setupStarted=true;
                state=null;page='home';
            }
            if(response.state){
                if(state?.locked||op==='wipe'||op==='backup'&&fields.action==='restore')clearPrivate();
                if(op==='settings'&&fields.settings.privacy!==prefs().privacy){
                    query='';groupFilter='';library.invalidate();
                }
                if(op==='style'||op==='remove')library.invalidate(fields.id);
                if(['switch','refresh','register','login','remove'].includes(op)){
                    historyToken++;recentHistory=null;auxLoading=false;
                }
                state=response.state;
                if(op==='switch'){switchFlash=true;groupFilter='';}
                if(!demo&&!['status','diagnostics'].includes(op))channel?.postMessage({event:op==='security'?'protected':'changed'});
                setupStarted=false;
                if(state.error)visibleError=state.error;
            }
            if(next)page=next;
            if(state?.busy==='login')page='login';
            else if(page==='login'&&state&&!state.busy)page='home';
            if(op==='switch'||op==='login'||op==='register'||op==='remove'||op==='style'){query='';groupFilter='';scroll=0;listPage=0;}
            if(changePageSize){scroll=0;listPage=0;}
            if(wasLogin&&!state?.busy)page='home';
            if(op==='switch'&&state?.verification){
                const v=state.verification;
                const seconds=new Intl.NumberFormat(document.documentElement.lang,{
                    style:'unit',unit:'second',unitDisplay:'short',maximumFractionDigits:2
                }).format(v.switchMs/1000);
                visibleNotice=[t('switched')+' · '+seconds+'.',t(v.verified?'usageVerified':'usageUnverified'),
                    state.message,!v.saved&&t('verifySaveFailed')].filter(Boolean).join(' ');
            }
            else if(op==='switch'&&state?.message)visibleNotice=state.message;
            else if(response.message||state?.message)toast(response.message||state.message);
            else if(['style','backup','security','project','repair','companion','startup'].includes(op))toast(t('saved'));
            else if(op==='switch'&&!demo){
                const elapsed=performance.now()-requestedAt;
                const short=elapsed<1000;
                const duration=new Intl.NumberFormat(document.documentElement.lang,{
                    style:'unit',unit:short?'millisecond':'second',unitDisplay:'short',
                    maximumFractionDigits:short?0:2
                }).format(short?elapsed:elapsed/1000);
                toast(t('switched')+' · '+duration);
            }
        }
    }catch(err){
        visibleError=t('failed');
    }finally{
        const remake=!(quiet && !visibleError && (state?.busy==='login'||!state));
        setPending('');
        // Retain edited pictures and fields after a rejected save. Locking or
        // disconnecting always discards that form and its private data.
        const retry=visibleError&&state&&!state.locked&&
            ((op==='style'&&page==='personalize')||(op==='note'&&page==='detail'));
        if(retry)showBanner();
        else if(remake){
            draw();
            const pane=document.querySelector('.pane');
            if(pane && !next && !wasLogin && !visibleError)pane.scrollTop=lastScroll;
        }
        poll();
        if(!demo&&state?.security?.pin&&visibleError&&!state.locked)refreshPrivate();
    }
}
// These three non-sensitive browser preferences are separate from the native
// settings schema. Force-close consent is deliberately never retained.
const switchPrefsKey='account-switch.switch-preferences.v1';
const switchFlags={verify:'verifyLive',launch:'launchOn',delay:'delaySwitch'};
let sampleSwitchPrefs={};
function readSwitchPrefs(){
    let data;
    if(demo)data=sampleSwitchPrefs;
    else try{data=JSON.parse(localStorage.getItem(switchPrefsKey));}catch{}
    return {verify:data?.verify===true,launch:data?.launch===true,delay:data?.delay===true};
}
function switchPreference(key){
    const input=el('input');
    input.type='checkbox';
    input.name=switchFlags[key];
    input.setAttribute('role','switch');
    input.checked=readSwitchPrefs()[key];
    input.onchange=()=>{
        const value={...readSwitchPrefs(),[key]:input.checked};
        if(demo)sampleSwitchPrefs=value;
        else try{localStorage.setItem(switchPrefsKey,JSON.stringify(value));}
        catch{input.checked=readSwitchPrefs()[key];toast(t(desktop?'savePreferenceError':'switchPreferenceError'));}
    };
    return el('label','preference',span('grow',t(input.name)),input);
}
window.addEventListener('storage',event=>{
    if(demo||page!=='settings'||(event.key!==switchPrefsKey&&event.key!==null))return;
    const current=readSwitchPrefs();
    for(const [key,name] of Object.entries(switchFlags)){
        const input=root.querySelector('.settings [name="'+name+'"]');
        if(input)input.checked=current[key];
    }
});

function confirmAction({heading,custom,body,accept,confirm,danger=false,force=false,verify=false,launch=false}){
    if(pending||dialog.open)return;
    const label=el('h2','',heading);label.id='dialog-title';
    const check=el('input'); check.type='checkbox';
    const options=verify||launch?readSwitchPrefs():{};
    const canDelay=verify&&featureSet()&&modeView==='dashboard'&&options.delay;
    const warning=para(t('forceWarn'));
    warning.id='force-warning';
    check.setAttribute('aria-describedby',warning.id);
    const note=force&&div('force-block',el('label','force',check,t('force')),warning);
    const submit=button(accept,()=>{
        if(pending)return;
        if(cancelSwitchDelay)return;
        const picks=[force&&check.checked,verify&&options.verify,launch&&options.launch];
        if(!canDelay){leaveDialog();confirm(...picks);return;}
        // Only a visible, still-open dashboard can complete this countdown.
        // Discard stale confirmations if the browser suspends or accounts change.
        const source=activeFor('codex')?.id;
        const until=Date.now()+10000;
        const tick=span('switch-remaining');
        tick.setAttribute('role','status');
        const fmt=new Intl.NumberFormat(document.documentElement.lang,{style:'unit',unit:'second',unitDisplay:'short'});
        const controller=new AbortController();
        let timerId;
        cancelSwitchDelay=()=>{
            clearTimeout(timerId);controller.abort();cancelSwitchDelay=null;
        };
        const abort=()=>{leaveDialog();refreshPrivate();};
        document.addEventListener('visibilitychange',()=>{if(document.hidden)abort();},{signal:controller.signal});
        window.addEventListener('pagehide',leaveDialog,{signal:controller.signal});
        dialog.replaceChildren(label,custom||'',tick,div('confirm-actions',cancel));
        cancel.focus();
        const stale=()=>!dialog.open||document.hidden||pending||Date.now()>until+2000;
        const update=async()=>{
            if(controller.signal.aborted)return;
            if(stale())return abort();
            const left=until-Date.now();
            tick.textContent=accept+' · '+fmt.format(Math.max(0,Math.ceil(left/1000)));
            if(left>0){timerId=setTimeout(update,Math.min(1000,left));return;}
            let current;
            try{current=await transport({op:'status'});}catch{}
            if(controller.signal.aborted)return;
            if(stale()||!current?.ok||current.state?.locked||current.state?.busy||
               !Array.isArray(current.state?.accounts)||
               current.state.accounts.find(row=>row.active&&row.provider==='codex')?.id!==source)return abort();
            leaveDialog();confirm(...picks);
        };
        update();
    },'',danger?'danger':'primary');
    const cancel=button(t('cancel'),leaveDialog,'','plain');cancel.autofocus=true;
    dialog.replaceChildren(label,custom||'',para(body,'dialog-body'),note||'',demo?para(t('fake'),'demo-note'):'',
        div('confirm-actions',cancel,submit));
    dialog.showModal();
}
function switchProfile(a,requireConfirmation=false){
    if(!a||a.active)return;
    const codex=a.provider==='codex';
    if(!requireConfirmation&&codex&&featureSet()&&prefs().quick&&health(a)==='ready'&&!prefs().privacy)
        return send('switch',{id:a.id,confirmed:true,force:false,verify:true},'home');
    confirmAction({heading:t('switchTo'),custom:identity(a),body:t(codex?'restart':'agSwitch'),accept:t('switchAct'),force:codex,
        verify:codex&&state.version!=='0.1.0',
        launch:codex&&canLaunch(),
        confirm:(force,verify,launch)=>send('switch',{id:a.id,confirmed:true,force,...(verify?{verify:true}:{}),...(launch?{launch:true}:{})},'home')});
}
function removeProfile(a){
    if(a.active)return;
    confirmAction({heading:t('remove'),custom:identity(a),body:t('removeHint'),accept:t('confirmRemove'),danger:true,
        confirm:()=>send('remove',{id:a.id,confirmed:true},'manage')});
}

function desktopStart(unavailable=false){
    const mark=div('start-brand',img('icons/128.png',44,44),productTitle());
    const picture=div('start-picture',img('assets/grove.jpg',420,482),mark);
    const primary=unavailable?button(t('retryStatus'),()=>send('status'),'refresh','primary full'):
        button(t('add'),()=>go('add'),'plus','primary full');
    const body=div('start-body',el('h1','',t(unavailable?'desktopError':'welcome')),
        para(t(unavailable?'desktopRetry':'desktopIntro'),'intro'),primary,
        button(t('tryDemo'),enterDemo,'play','secondary full'),
        !unavailable&&div('start-links',button(t('settings'),()=>go('settings'),'settings','link'),
            button(t('guide'),()=>go('guide'),'group','link')));
    return [div('pane desktop-start',div('start-card',picture,body))];
}
function welcome(){
    if(desktop)return desktopStart(true);
    const action=()=>send('connect');
    const retry=()=>send('status');
    const local=installer.startsWith('http:');
    return [
        brandHeader(false),
        div('pane welcome',
            div('onboard-scene',img('assets/grove.jpg',352,154),img('setup.svg',352,154)),
            el('h2','',t(setupStarted?'setupTitle':'title')),
            para(t(setupStarted?(macBuild()?'macSetup':local?'localHint':'setupHint'):'intro'),'intro'),
            button(t(setupStarted?'retry':'connect'),setupStarted?retry:action,setupStarted?'refresh':'download','primary full'),
            !setupStarted&&div('privacy',icon('privacy'),para(t(macBuild()?'macSetup':local?'privateSetup':'setup'))),
            div('onboard-actions',
                button(t(setupStarted?'redownload':'retry'),setupStarted?action:retry,'','link'),
                span('divider'),button(t('tryDemo'),enterDemo,'','link'))
        )
    ];
}
function avatar(a){
    const name=(prefs().privacy?'':a.name||title(a)).split('@')[0];
    const chars=name.trim().split(/[ ._-]+/).slice(0,2).map(w=>Array.from(w)[0]||'').join('').toLocaleUpperCase();
    const hash=Array.from(String(a.id)).reduce((n,s)=>(n*31+s.charCodeAt(0))%997,0);
    const node=span('avatar tint'+hash%5,chars||icon('user'));
    if(!prefs().privacy&&a.style?.accent){
        node.classList.add('has-accent');node.style.setProperty('--custom',validAccent(a.style.accent));
    }
    if(a.style?.hasAvatar&&!prefs().privacy)library.paint(node,a,'avatar');
    node.setAttribute('aria-hidden','true');
    return node;
}
function identity(a){
    const secondary=prefs().privacy?providerName(a):
        a.email&&a.email!==title(a)?a.email:a.name!==title(a)?a.name:'';
    return div('identity',avatar(a),div('grow',clip(title(a),'name'),secondary&&clip(secondary,'sub')));
}
function label(key,text){
    return div('line',span('muted',t(key)),span('value',text));
}
function gauge(n,windowKey,when){
    if(!Number.isFinite(n))return null;
    const bar=el('progress',n<20?'critical':'');
    bar.max=100;bar.value=n;
    bar.setAttribute('aria-label',t(windowKey));
    const period={remaining5:'five',remaining7:'weekly',remaining30:'thirty'}[windowKey];
    const label=span('window',span('window-wide',t(windowKey)),
        span('window-short',t(windowKey.replace('remaining','short'))));
    const stamp=span('stamp');
    if(Number.isFinite(Date.parse(when))){
        const clock=el('time','reset-clock',date(when,period==='five'?'time':'full'));
        clock.dateTime=when;
        stamp.title=t('resets')+' '+date(when);
        stamp.append(span('stamp-label',t('resets')),clock);
        if(period==='five')stamp.append(span('stamp-sep','·'),countdownNode(when));
        stamp.classList.toggle('due',Date.parse(when)<=Date.now());
    }else stamp.append('—');
    return div('gauge '+period,label,bar,span('percent',pct(n)),stamp);
}
function quota(a,expanded=false){
    const u=a.usage||{};
    const five=expanded||prefs().showFive||!Number.isFinite(u.weekly);
    const grouped=a.provider==='antigravity'&&!expanded&&Array.isArray(u.groups)&&u.groups.length;
    const bars=grouped?div('quota-groups'):div('bars',five&&gauge(u.five,'remaining5',u.resetFive),
        gauge(u.weekly,'remaining7',u.resetWeekly),gauge(u.thirty,'remaining30',u.resetThirty));
    // Named model groups have independent limits and reset times. Combining
    // them into a single percentage could make an exhausted model look ready.
    if(grouped)for(const group of u.groups){
        bars.append(div('quota-group',clip(group.name,'group-name'),quota({usage:group})));
    }
    if(!bars.childElementCount)bars.append(span('unavailable',icon('info'),t('unavailable')));
    if(a.error&&bars.querySelector('progress')){
        const warning=span('stale',icon('warning'),t('stale'));
        warning.title=prefs().privacy?t('error'):a.error;
        bars.append(warning);
    }
    if(u.warning&&!expanded){
        const warning=span('stale',icon('warning'),t('notice'));
        warning.title=prefs().privacy?t('notice'):u.warning;
        bars.append(warning);
    }
    return bars;
}
function providerTitle(service,count=sameGroup({provider:service}).length){
    return div('section-title',el('h2','',providers[service]),span('count',count),span('rule'));
}
function wallpaperButton(a){
    const codex=a.provider==='codex';
    const hasImage=codex&&windowsBuild()&&a.style?.hasWallpaper;
    const level=hasImage&&Number.isFinite(a.style.intensity)?
        (a.style.overlay?a.style.intensity+'%':state.capabilities?.zeroOpacity?'0%':''):'';
    const label=t('personalize')+(codex&&a.active?'':' · '+title(a));
    const open=()=>{originPage='home';accountId=a.id;go('personalize');};
    const node=button('',open,'paint','wallpaper-action');
    node.setAttribute('aria-label',label);
    const description=[codex&&t('wallpaper'),level&&t('intensity')+' '+level].filter(Boolean).join(' · ');
    if(description)node.setAttribute('aria-description',description);
    node.title=[label,description].filter(Boolean).join(' · ');
    if(codex&&a.active)node.append(span('wallpaper-label',t('personalize')));
    if(level)node.append(span('saved-opacity',level));
    return node;
}
function billingError(code){
    if(typeof code==='string'&&code.startsWith('A subscription check just ran.'))return t('billingCooldown');
    const key={signin:'billingSignIn',forbidden:'billingDenied',rateLimited:'billingLimited',
        invalid:'billingInvalid',mismatch:'identityDrift'}[code];
    return t(typeof key==='string'?key:'billingFailed');
}
function billingSource(a){
    const record=subscription(a);
    const node=span('billing-source');
    node.dataset.checkedAt=record.checkedAt||'';
    node.dataset.failed=String(!!a.subscriptionError);
    refreshSource(node);
    return node;
}
function refreshSource(node){
    const live=node.dataset.failed!=='true'&&freshSubscription(node.dataset.checkedAt);
    const caption=t(live?'billingFresh':'billingCached');
    if(node.textContent===caption)return;
    node.textContent=caption;
    node.classList.toggle('recent',live);
    node.title=t('checked')+' · '+date(node.dataset.checkedAt);
}
function accountSignals(a){
    if(prefs().privacy||a.provider!=='codex')return null;
    const record=subscription(a),plan=planFor(a),u=a.usage||{},items=[];
    if(plan)items.push(clip(plan,'plan'));
    if(record){
        const expiry=date(record.validUntil,'date');
        const term=record.willRenew===true?'renews':
            record.willRenew===false?'ends':'valid';
        if(record.delinquent===true)items.push(span('balance-warning',icon('warning'),t('billingDue')));
        if(!record.active){
            if(a.active)items.push(clip(t('billingInactive'),'balance-warning'));
        }else if(expiry!=='—')items.push(clip(t(term)+' '+expiry,'term'));
        else if(record.willRenew!=null)items.push(clip(t(record.willRenew?'autoRenewOn':'autoRenewOff'),'term'));
        items.push(billingSource(a));
    }else{
        const until=validUntil(a);
        if(date(until,'date')!=='—'){
            const expiry=clip(t('valid')+' '+date(until,'date'),'term');
            expiry.title=expiry.textContent+'. '+t('asOfLogin')+(snapshotAt(a)?' · '+date(snapshotAt(a)):'');
            items.push(expiry);
        }
        if(billingOn()&&a.subscriptionError==='mismatch')
            items.push(button(t('reviewLoginAction'),()=>detail(a),'warning','review-signin'));
        else if(billingOn()&&a.subscriptionError)items.push(clip(t('billingMissing'),'balance-warning'));
    }
    if(u.credits!=null)items.push(clip(t('credits')+' '+u.credits,'balance'));
    if(u.resets!=null)items.push(clip(t('resetCount')+' '+u.resets,'reset-bank'));
    return items.length?div('signal-line'+(a.active?' active-meta':''),...items):null;
}
function profileRow(a){
    const plan=planFor(a);
    const upgraded=featureSet(),hidden=prefs().privacy;
    const hero=upgraded&&a.provider==='codex'&&a.active;
    const item=div('profile'+(a.active?' active':'')+(hero?' hero':'')+(a.provider==='antigravity'?' alternate':''));
    if(upgraded){
        if(!hidden)item.style.setProperty('--custom',validAccent(a.style?.accent));
        if(a.active&&!hidden&&a.style?.hasWallpaper)library.paint(item,a,'wallpaper');
        if(hero&&switchFlash)item.classList.add('switched');
    }
    const info=button('',()=>detail(a),'','profile-title');
    info.setAttribute('aria-label',t('account')+' · '+title(a));
    info.title=t('account')+' · '+title(a);
    info.append(identity(a));
    if(a.active){
        const live=span('live',span('dot'),t('active'));
        live.title=t('active');
        info.append(live);
    }
    else if(a.pinned)info.append(icon('pin'));
    const top=div('profile-top',info);
    if(upgraded&&!a.active){
        const flag=visibleHealth(a,hidden);
        const showWarning=flag!=='ready'&&(!a.error||flag==='billingInactive')&&flag!=='unknown';
        if(showWarning&&(hidden||a.subscriptionError!=='mismatch'))top.append(span('health '+flag,t(flag)));
        if(flag==='ready'&&plan&&!hidden)top.append(clip(plan,'list-plan'));
    }
    if(upgraded&&!hidden)top.append(wallpaperButton(a));
    if(a.active){
        if(hero&&wide()&&canLaunch()&&!demo)
            top.append(tool('launch',()=>send('launch',{id:a.id}),'external','hero-launch'));
        if(!upgraded||hidden)top.append(tool('account',()=>detail(a),'info','profile-info'));
    }else{
        const quick=button(t('switchAct')+' · '+title(a),()=>switchProfile(a),'switch','quick',true);
        top.append(quick);
    }
    const action=button('',()=>detail(a),'','bar-button');
    action.title=t('account')+' · '+title(a);
    action.append(span('sr-only',action.title),quota(a));
    item.append(top,action);
    const signals=accountSignals(a);
    if(signals)item.append(signals);
    return item;
}
function rowsFor(container,pager){
    const fragment=document.createDocumentFragment();
    const search=query.trim().toLocaleLowerCase();
    const hidden=prefs().privacy;
    const filtered=accounts().filter(a=>{
        const fields=hidden?[title(a),a.provider]:
            [title(a),a.note,a.email,a.name,a.provider,planFor(a),a.style?.folder];
        return (!groupFilter||groupFilter===(a.style?.folder?'named:'+a.style.folder:'empty'))&&
            fields.some(s=>s?.toLocaleLowerCase().includes(search));
    });
    const services=Object.keys(providers);
    const ordered=services.flatMap(service=>filtered.filter(a=>a.provider===service)
        .sort((a,b)=>Number(Boolean(b.active))-Number(Boolean(a.active))||Number(Boolean(b.pinned))-Number(Boolean(a.pinned))));
    const size=prefs().rows;
    const totalPages=Math.ceil(ordered.length/size);
    listPage=Math.max(0,Math.min(listPage,totalPages-1));
    const start=listPage*size;
    const shown=ordered.slice(start,start+size);
    for(const service of services){
        const list=shown.filter(a=>a.provider===service);
        if(list.length)fragment.append(providerTitle(service,list.length),...list.map(profileRow));
    }
    if(!shown.length)fragment.append(div('empty',icon('search'),el('h3','',t('noMatch')),button(t('clearSearch'),()=>{query='';groupFilter='';draw();},'','link')));
    if(!wide()&&featureSet()&&prefs().layout==='dashboard'&&!listPage&&!search&&!groupFilter)
        fragment.append(trendViews(context()).side());
    container.replaceChildren(fragment);
    pager.hidden=totalPages<=1;
    const [prev,counter,next]=pager.children;
    counter.textContent=(start+1)+'–'+(start+shown.length)+' / '+ordered.length;
    prev.disabled=listPage===0;
    next.disabled=listPage>=totalPages-1;
}
function dashboard(){
    if(desktop&&!demo&&!accounts().length)return desktopStart();
    if(!accounts().length)return [brandHeader(),div('pane empty',icon('group'),el('h2','',t('welcome')),
        para(t('welcomeHint'),'intro'),button(t('add'),()=>go('add'),'plus','primary'),
        featureSet()&&button(t('guide'),()=>go('guide'),'group','link'))];
    const previous=accounts().find(a=>a.previous&&!a.active);
    const list=div('pane dashboard rows-'+prefs().rows);
    const field=el('input');
    const prompt=previous&&!wide()?'shortSearch':'search';
    Object.assign(field,{type:'search',placeholder:t(prompt),value:query,autocomplete:'off',spellcheck:false});
    field.setAttribute('aria-label',t('search'));
    const turn=offset=>{
        listPage+=offset;scroll=0;
        rowsFor(list,pager);list.scrollTop=0;
        const requested=offset>0?next:prev;
        (requested.disabled?(offset>0?prev:next):requested).focus({preventScroll:true});
    };
    const prev=tool('previousPage',()=>turn(-1),'back');
    const next=tool('nextPage',()=>turn(1),'arrow');
    const counter=span('page-count');
    counter.setAttribute('aria-live','polite');
    const pager=div('pager',prev,counter,next);
    field.oninput=()=>{query=field.value;scroll=0;listPage=0;rowsFor(list,pager);list.scrollTop=0;};
    const filters=el('select','folder-select');
    filters.setAttribute('aria-label',t('folder'));
    filters.name='groupFilter';
    const groups=new Set(accounts().map(a=>a.style?.folder).filter(Boolean));
    if(featureSet()&&!prefs().privacy&&groups.size){
        filters.append(new Option(t('folders'),'',false,!groupFilter));
        for(const g of [...groups].sort((a,b)=>a.localeCompare(b))){
            filters.append(new Option(g,'named:'+g,false,groupFilter==='named:'+g));
        }
        if(accounts().some(a=>!a.style?.folder))filters.append(new Option(t('noFolder'),'empty',false,groupFilter==='empty'));
        filters.onchange=()=>{groupFilter=filters.value;listPage=0;scroll=0;draw();root.querySelector('.folder-select')?.focus();};
    }
    const folder=filters.length&&el('label','folder-control'+(groupFilter?' applied':''),icon('folder'),filters,icon('moveDown'));
    if(folder)folder.title=filters.selectedOptions[0]?.text||t('folders');
    const previousAction=previous&&button(t(wide()?'previous':'shortPrevious'),()=>switchProfile(previous),'return','secondary quick-back');
    if(previousAction){
        previousAction.title=t('previous')+' · '+title(previous);
        previousAction.setAttribute('aria-label',t('previous'));
    }
    const toolbar=div('search-bar',el('label','finder',icon('search'),field,el('kbd','key-hint','/')),
        folder||null,previousAction);
    rowsFor(list,pager);
    if(featureSet()&&wide()){
        const col=div('accounts-column',toolbar,list,pager);
        return [brandHeader(),div('pane workspace',col,trendViews(context()).side())];
    }
    const manage=button(t('manage'),()=>go('manage'),'controls','secondary');
    const add=button(t('add'),()=>go('add'),'plus','primary');
    const footer=el('footer','home-actions',featureSet()&&tool('insights',()=>go('usage'),'chart','usage-button'),
        featureSet()&&tool('smart',()=>go('smart'),'spark','smart-button'),manage,add);
    return [brandHeader(),toolbar,list,pager,footer];
}

async function move(a,b){
    if(!b||a.id===b.id||a.provider!==b.provider||pending)return;
    await send('move',{id:a.id,to:b.id});
    if(page==='manage'&&!state?.locked){
        const row=[...root.querySelectorAll('.manage-row')].find(el=>el.dataset.account===a.id);
        row?.querySelector('.manage-profile')?.focus({preventScroll:true});
        row?.scrollIntoView({block:'nearest'});
    }
}
function managePage(){
    const pane=div('pane inset',para(t('manageHint')),para(t('sortHint'),'hint reorder-hint'));
    for(const provider of Object.keys(providers)){
        const list=accounts().filter(a=>a.provider===provider);
        if(!list.length)continue;
        pane.append(providerTitle(provider));
        list.forEach((a,i)=>{
            const grip=span('grip',icon('grip'));
            grip.title=t('drag');grip.draggable=true;
            const choose=button('',()=>detail(a),'','manage-profile');
            choose.append(identity(a));
            choose.setAttribute('aria-keyshortcuts','Alt+ArrowUp Alt+ArrowDown');
            choose.onkeydown=e=>{
                if(!e.altKey||e.ctrlKey||e.metaKey||e.shiftKey||!['ArrowUp','ArrowDown'].includes(e.key))return;
                e.preventDefault();
                move(a,list[i+(e.key==='ArrowUp'?-1:1)]);
            };
            const pin=tool(a.pinned?'unpin':'pin',()=>send('pin',{id:a.id,pinned:!a.pinned}),'pin',a.pinned?'pinned':'');
            const up=tool('up',()=>move(a,list[i-1]),'moveUp');
            const down=tool('down',()=>move(a,list[i+1]),'moveDown');
            up.disabled=!i;down.disabled=i===list.length-1;
            const row=div('manage-row',grip,choose,a.active&&span('dot selected-dot'),pin,up,down);
            row.dataset.account=a.id;
            grip.ondragstart=e=>{dragFrom=a;e.dataTransfer.effectAllowed='move';e.dataTransfer.setData('text/plain',projectName);};
            grip.ondragend=()=>{dragFrom=null;pane.querySelectorAll('.over').forEach(n=>n.classList.remove('over'));};
            row.ondragover=e=>{if(dragFrom&&dragFrom.provider===provider&&a!==dragFrom){e.preventDefault();row.classList.add('over');}};
            row.ondragleave=()=>row.classList.remove('over');
            row.ondrop=e=>{e.preventDefault();row.classList.remove('over');if(dragFrom)move(dragFrom,a);dragFrom=null;};
            pane.append(row);
        });
    }
    if(!accounts().length)pane.replaceChildren(el('h3','',t('welcome')));
    return [titleRow(t('manageTitle'),()=>go('home')),pane,
        el('footer','',button(t('add'),()=>go('add'),'plus','primary grow'))];
}
function consentFor(provider){
    const settings=prefs();
    return [t('consent'),settings.monitor&&t(desktop?'desktopMonitorConsent':'monitorConsent'),
        provider==='codex'&&billingOn()&&t('billingConsent'),
        settings.autoReset&&provider==='codex'&&t('spendIntro')].filter(Boolean).join('\n\n');
}
function loginDiffers(error){
    return /current codex login does not match|different login detected|login changed outside|current account changed|different sign-in for this user/i.test(error||'');
}
function registerCurrent(){
    return button(t('register'),()=>confirmAction({heading:t('register')+' · Codex',
        body:t('reviewLogin')+'\n\n'+consentFor('codex'),accept:t('register'),
        confirm:()=>send('register',{provider:'codex',confirmed:true},'home')}),'laptop','secondary recover-login');
}
function subscriptionPanel(a){
    if(prefs().privacy||a.provider!=='codex'||!billingAvailable())return null;
    const active=billingOn(),record=subscription(a),error=active&&a.subscriptionError;
    const checked=snapshotAt(a),expiry=validUntil(a);
    const panel=el('section','billing-panel',
        div('billing-head',el('h3','grow',t('subscription')),record?billingSource(a):
            span('snapshot-label',t(expiry||checked?'loginSnapshot':'unknown'))));
    if(record){
        panel.append(label('accountState',t(record.active?'billingActive':'billingInactive')));
        if(record.validUntil)panel.append(label('valid',date(record.validUntil,'date')));
        panel.append(label('renewal',t(record.willRenew==null?'notReported':record.willRenew?'autoRenewOn':'autoRenewOff')),
            label('paymentPastDue',t(record.delinquent==null?'notReported':record.delinquent?'yes':'no')),
            label('checked',date(record.checkedAt)));
        if(record.delinquent===true)panel.classList.add('needs-review');
    }else{
        if(expiry)panel.append(label('valid',date(expiry,'date')));
        if(checked)panel.append(label('checked',date(checked)));
        if(expiry||checked)panel.append(para(t('asOfLogin')));
    }
    if(error)panel.append(para(billingError(error),'billing-error'));
    if(active){
        const read=()=>send('subscription',{id:a.id,confirmed:true});
        const run=()=>root.querySelector('.pane[data-edited=true]')?
            confirmAction({heading:t('discard'),body:t('discardDraft'),accept:t('discard'),danger:true,confirm:read}):read();
        panel.append(button(t('refreshBilling'),run,'refresh','link request-billing'));
    }else{
        panel.append(para(t('billingOptIn')));
    }
    return panel;
}
function detailPage(){
    const a=getAccount(accountId);
    if(!a){page='home';return dashboard();}
    const u=a.usage||{}, plan=planFor(a), valid=validUntil(a);
    const mismatch=a.provider==='codex'&&(loginDiffers(a.error)||billingOn()&&a.subscriptionError==='mismatch');
    const pin=tool(a.pinned?'unpin':'pin',()=>send('pin',{id:a.id,pinned:!a.pinned}),'pin',a.pinned?'pinned':'');
    const detail=div('pane inset',div('detail-head',identity(a),pin,tool('refresh',()=>send('refresh',{id:a.id}),'refresh')),
        a.error&&alertBox(prefs().privacy?t('error'):mismatch?t('identityDrift'):a.error),
        mismatch&&!prefs().privacy&&registerCurrent(),
        u.warning&&alertBox(prefs().privacy?t('notice'):u.warning,'notice'),
        div('section-title',el('h2','',providerName(a)),a.active&&span('live',span('dot'),t('active')),span('rule')));
    if(featureSet()){
        const st=visibleHealth(a,prefs().privacy);
        const status=div('status-row',span('health '+st,t(st)),
            !prefs().privacy&&a.style?.folder&&span('folder-chip',icon('folder'),clip(a.style.folder)),
            !prefs().privacy&&button(t('personalize'),()=>go('personalize'),'paint','link'));
        detail.insertBefore(status,detail.children[1]);
        if(!prefs().privacy&&a.email&&sameGroup(a).some(b=>b.id!==a.id&&b.email?.toLocaleLowerCase()===a.email.toLocaleLowerCase()))
            detail.insertBefore(alertBox(t('duplicate'),'notice'),status.nextSibling);
        if(['expired','error'].includes(st))detail.append(para(t('relogin'),'notice-text'));
    }
    if(u.groups?.length){
        for(const group of u.groups) detail.append(el('h3','',group.name),quota({usage:group},true));
    }else detail.append(quota(a,true));
    const subscriptionView=subscriptionPanel(a),privateMode=prefs().privacy;
    const showSnapshot=!privateMode&&!subscriptionView&&valid;
    detail.append(div('facts',
        label('updated',date(a.updatedAt)),!privateMode&&plan&&label('plan',plan),
        !privateMode&&u.credits!=null&&label('credits',u.credits),
        u.resets!=null&&label('resetCount',String(u.resets)),showSnapshot&&label('valid',date(valid,'date')),
        showSnapshot&&snapshotAt(a)&&label('checked',date(snapshotAt(a))),
        showSnapshot&&para(t('asOfLogin'))));
    if(subscriptionView)detail.append(subscriptionView);
    const input=el('input','edit-note');
    Object.assign(input,{value:a.note||'',placeholder:t('noteHint'),autocomplete:'off'});
    // Native notes are bounded in Unicode code points, not UTF-16 units.
    function limitNote(){
        const chars=Array.from(input.value);
        if(chars.length>80)input.value=chars.slice(0,80).join('');
    }
    input.oninput=e=>{detail.dataset.edited='true';if(!e.isComposing)limitNote();};
    input.oncompositionend=limitNote;
    input.setAttribute('aria-label',t('note'));
    const save=button(t('save'),()=>send('note',{id:a.id,note:input.value.trim()},originPage),'','primary');
    input.onkeydown=e=>{if(e.key==='Enter'&&!e.isComposing){e.preventDefault();save.click();}};
    if(!prefs().privacy)detail.append(el('h3','',t('note')),div('editor',input,save));
    else detail.append(para(t('privacyHint')));
    if(featureSet()&&a.provider==='codex'){
        detail.append(button(t('analytics'),()=>{chartSettings.id=a.id;go('usage');},'chart','link menu'));
        if(windowsBuild()&&!demo){
            const projectOp=action=>send('project',{id:a.id,action});
            detail.append(el('h3','section-label',t('project')),para(t('projectHint')));
            if(a.projectSet)detail.append(div('safe-state',icon('folder'),t('selectedFolder')));
            detail.append(div('button-pair',button(t('chooseFolder'),()=>projectOp('choose'),'folder','link'),
                a.projectSet&&button(t('clearFolder'),()=>projectOp('clear'),'close','delete')));
        }
    }
    return [titleRow(t('account'),()=>go(originPage)),detail,
        a.active&&a.provider==='codex'&&canLaunch()&&!demo&&el('footer','',button(t('launch'),()=>send('launch',{id:a.id}),'external','primary')),
        !a.active&&el('footer','',
        button(t('remove'),()=>removeProfile(a),'trash','delete'),button(t('switchAct'),()=>switchProfile(a),'switch','primary'))];
}
function addPage(){
    const group=div('segmented');
    const consent=consentFor(mode);
    for(const [provider,name] of Object.entries(providers)){
        const control=button(name,()=>{mode=provider;draw();},'','grow');
        control.setAttribute('aria-pressed',String(mode===provider));
        group.append(control);
    }
    const addAction=(op,titleKey,desc,symbol)=>{
        const start=()=>confirmAction({
            heading:t(titleKey)+' · '+providers[mode],
            body:op==='register'?consent:t(desc)+' '+consent,accept:t(demo?'addDemo':titleKey),
            confirm:()=>send(op,op==='register'?{provider:mode,confirmed:true}:{provider:mode},'home')
        });
        const node=button('',start,'','add-choice');
        node.append(span('chip',icon(symbol)),div('grow',el('h3','',t(titleKey)),para(t(desc))),icon('chevron'));
        return node;
    };
    return [titleRow(t('add'),()=>go('home')),div('pane inset',
        el('h3','',t('provider')),group,
        addAction('register','register','registerHint','laptop'),addAction('login','signIn','signInHint','external'),
        div('privacy',icon('privacy'),para(demo?t('fake'):consent)),
        featureSet()&&button(t('guide'),()=>go('guide'),'group','link menu'))];
}
function loginPage(){
    return [brandHeader(false),div('pane empty',span('spinner'),el('h2','',t('pending')),
        para(t('pendingHint'),'intro'),button(t('cancel'),()=>send('cancel',{},'home'),'close','secondary'))];
}

const riskNotice=key=>key==='quick'?(desktop?'desktopQuickWarn':'quickWarn'):(desktop?'desktopAutoWarn':'autoWarn');
async function change(key,value){
    const settings={...prefs(),[key]:value};
    const position=document.querySelector('.settings')?.scrollTop||0;
    function restore(){
        const panel=document.querySelector('.settings');
        if(!panel)return;
        panel.scrollTop=position;
        panel.querySelector('[name="'+key+'"]')?.focus({preventScroll:true});
    }
    async function apply(){
        await send('settings',{settings});
        restore();
    }
    if(key==='monitor'&&!value){settings.autoReset=false;if(featureSet())settings.autoSwitch=false;}
    if(key==='tray'&&!value&&settings.hideOnClose)settings.hideOnClose=false;
    // An older connector has no directUsage field. Do not send it new keys.
    // A legacy reader preference alone never opts someone into direct reads.
    if(key==='keepReaders'&&Object.hasOwn(settings,'directUsage'))settings.directUsage=!!value;
    if(key==='keepReaders'&&value){
        draw();restore();
        confirmAction({heading:t(key),body:t('readerConsent'),accept:t('turnOn'),confirm:apply});
        return;
    }
    if((key==='liveBilling'||key==='checkReleases')&&value){
        draw();restore();
        confirmAction({heading:t(key),body:t(key==='liveBilling'?'billingConsent':'checkConsent'),accept:t('turnOn'),confirm:apply});
        return;
    }
    if((key==='quick'||key==='autoSwitch')&&value){
        draw();restore();
        confirmAction({heading:t(key),body:t(riskNotice(key)),accept:t('turnOn'),confirm:apply});
        return;
    }
    if(key==='autoReset'&&value){
        draw();
        restore();
        confirmAction({heading:t('spend'),body:t('spendHint'),accept:t('enable'),confirm:apply});
        return;
    }
    if(!desktop&&!demo&&key==='autoUpdate'&&value){
        setPending('permission');
        let allowed=false;
        try{allowed=state.hosted&&await globalThis.chrome?.permissions?.request({permissions:['downloads']});}catch{}
        setPending('');
        if(!allowed){visibleError=t('downloadPermission');draw();restore();return;}
    }
    if(!desktop&&!demo&&((key==='low'&&value>0&&!prefs().low)||(key==='monitor'&&value&&settings.low>0))){
        setPending('permission');
        let allowed=false;
        try{allowed=await globalThis.chrome?.permissions?.request({permissions:['notifications']});}catch{}
        setPending('');
        if(!allowed){
            visibleError=t('permission');
            draw();
            restore();
            return;
        }
    }
    await apply();
}
function pref(key,options,disabled=false,caption=key){
    const v=prefs()[key];
    const input=el(options?'select':'input');
    if(options){
        for(const [id,text] of Object.entries(options)){
            input.append(new Option(text,id,false,String(v)===id));
        }
    }else{
        input.type='checkbox';
        input.checked=Boolean(v);
        input.setAttribute('role','switch');
    }
    input.name=key;input.disabled=disabled;
    input.onchange=()=>change(key,options?(typeof v==='number'?Number(input.value):input.value):input.checked);
    return el('label','preference',span('grow',t(caption)),input);
}
function slider(key,max,suffix){
    const input=el('input'),out=el('output');
    Object.assign(input,{type:'range',name:key,min:0,max,step:1,value:prefs()[key]||0});
    out.value=input.value+suffix;
    input.oninput=()=>{out.value=input.value+suffix;root.style.setProperty('--'+key,out.value);};
    input.onchange=()=>change(key,Number(input.value));
    return el('label','range-field',span('',t(key)),input,out);
}
function startupControl(){
    if(!nativeDesktop()||!state.capabilities.startup)return null;
    const enabled=state.startup===true;
    const toggle=el('input');
    Object.assign(toggle,{name:'startup',checked:enabled,type:'checkbox'});
    toggle.setAttribute('role','switch');
    toggle.onchange=()=>{
        const desired=toggle.checked;
        toggle.checked=enabled;
        confirmAction({heading:t('startup'),body:t(desired?'startupEnable':'startupDisable'),
            accept:t(desired?'turnOn':'off'),confirm:()=>send('startup',{enabled:desired,confirmed:true})});
    };
    return el('label','preference',span('grow',t('startup')),toggle);
}
function releaseControls(){
    if(!nativeDesktop()||!state.capabilities.updates)return null;
    const release=state.release;
    const valid=release&&/^\d+\.\d+\.\d+$/.test(release.version);
    const box=div('release-settings',pref('checkReleases'),para(t('checkConsent')));
    if(valid){
        box.append(label('latestRelease','v'+release.version),
            label('updated',date(release.checkedAt)));
    }
    box.append(div('button-pair',
        button(t('update'),()=>send('checkrelease',{confirmed:true}),'refresh','link check-release'),
        valid&&release.newer===true&&button(t('openRelease'),()=>send('openrelease',{confirmed:true}),'external','secondary open-release')));
    return box;
}
function settingsPage(){
    const settings=prefs();
    const levels={0:t('off')};
    for(let i=1;i<=99;i++)levels[i]=i+'%';
    const update=state.updateAvailable?'updateAvailable':'update';
    const section=k=>el('h2','section-label',t(k));
    const native=nativeDesktop(),mac=macBuild();
    const trayAvailable=mac||settings.tray;
    const readers=state.capabilities?.readerPool&&Object.hasOwn(settings,'keepReaders');
    const pauseReaders=state.security?.pin||settings.autoReset||settings.liveBilling;
    const localOnly=readers&&settings.keepReaders&&settings.directUsage!==true;
    const quotaWindows={five:t('five'),weekly:t('weekly')};
    const pane=div('pane inset settings',
        section('display'),
        pref('theme',{system:t('system'),light:t('light'),dark:t('dark')}),
        pref('language',{system:t('system'),en:'English','zh-CN':'简体中文',it:'Italiano',
            ...featureSet()&&{es:'Español',hi:'हिन्दी'}}),
        featureSet()&&pref('layout',{comfortable:t('comfortable'),compact:t('compact'),dashboard:t('dashboard')}),
        featureSet()&&pref('privacy'),featureSet()&&para(t('privacyHint')),
        featureSet()&&slider('glass',60,'%'),featureSet()&&slider('blur',24,'px'),
        pref('rows',{3:3,5:5,8:8}),pref('showFive'),
        ...desktop?[]:[pref('badge'),pref('window',quotaWindows),para(t('fallback'))],
        state.version!=='0.1.0'&&section('switchPreferences'),
        state.version!=='0.1.0'&&switchPreference('verify'),canLaunch()&&switchPreference('launch'),
        featureSet()&&switchPreference('delay'),featureSet()&&para(t(desktop?'desktopSwitchHint':'switchHint')),
        ...featureSet()&&!desktop?[section('shortcuts'),para(t('shortcutHint')),
            el('code','hotkeys','chrome://extensions/shortcuts'),para(t('shortcutTip'))]:[],
        featureSet()&&pref('quick'),featureSet()&&para(t(riskNotice('quick'))),
        section('automation'),
        pref('monitor'),para(t(desktop?'desktopMonitor':'monitorHint')),
        !desktop&&pref('low',levels,!settings.monitor),
        readers&&pref('keepReaders',null,pauseReaders&&!settings.keepReaders),
        readers&&para(t(pauseReaders?'readerPause':localOnly?'readerLocal':'readerHint')),
        localOnly&&!pauseReaders&&settings.directUsage===false&&
            button(t('readerUpgrade'),()=>change('keepReaders',true),'refresh','secondary full'),
        billingAvailable()&&pref('liveBilling'),billingAvailable()&&para(t('billingConsent')),
        featureSet()&&pref('autoSwitch',null,!settings.monitor),featureSet()&&para(t(riskNotice('autoSwitch'))),
        pref('autoReset',null,!settings.monitor),para(t('spendIntro')),
        button(t('log'),()=>go('log'),'log','link menu'),
        featureSet()&&section('security'),
        featureSet()&&button(t('security'),()=>go('security'),'lock','secondary full'),
        featureSet()&&button(t('guide'),()=>go('guide'),'group','link menu'),
        (windowsBuild()||native)&&section(mac?'menuBar':'desktop'),
        startupControl(),
        windowsBuild()&&pref('tray',null,demo&&!native),
        native&&!mac&&pref('hideOnClose',null,!settings.tray),
        windowsBuild()&&Object.hasOwn(settings,'highlightPointer')&&pref('highlightPointer',null,demo),
        native&&pref('badge',null,!trayAvailable,mac?'menuPercent':'trayPercent'),
        native&&pref('window',quotaWindows,!trayAvailable),native&&para(t('fallback')),
        native&&pref('low',levels,!trayAvailable||!settings.monitor),
        native&&(!trayAvailable||!settings.monitor)&&para(t(trayAvailable?'monitorForAlerts':'enableTray')),
        windowsBuild()&&pref('restoreProject',null,demo),windowsBuild()&&para(t('projectHint')),
        windowsBuild()&&pref('widget',null,demo),
        windowsBuild()&&para(t(desktop?'desktopCompanion':'companionHint')),
        windowsBuild()&&!demo&&div('button-pair',button(t('startCompanion'),()=>send('companion',{action:'start'}),'play','link'),
            button(t('stopCompanion'),()=>send('companion',{action:'stop'}),'stop','link')),
        ...desktop?[section(mac?'desktopMac':'desktopApp'),label('desktopVersion',state.version||'—'),releaseControls(),para(t('shortcutTip'))]:[
            featureSet()&&!demo&&!sideMode&&button(t('sidePanel'),()=>route('openside'),'panel','link menu'),
            featureSet()&&!demo&&button(t('openDashboard'),()=>route('dashboard'),'expand','link menu'),
            section('connector'),label('version',extension?.getManifest?.().version||state.version||'—'),label('connector',state.version||'—')],
        featureSet()&&button(t(desktop?'desktopCheck':'diagnostics'),()=>demo?go('diagnostics'):send('diagnostics',{},'diagnostics'),'pulse','secondary full'),
        ...desktop?[]:[featureSet()&&!mac&&pref('autoUpdate',null,!state.hosted||demo),featureSet()&&!mac&&para(t('downloadNote')),
            pref('updates'),button(t(update),()=>send('update'),state.updateAvailable?'download':'refresh','link menu'),para(t(mac?'macSetup':'updateNote'))],
        demo&&button(t('exitDemo'),exitDemo,'exit','secondary full'));
    return [titleRow(t('settings'),()=>go('home')),pane];
}
function logPage(){
    const pane=div('pane inset');
    if(prefs().privacy)pane.append(para(t('privacyHint')),button(t('showIdentity'),()=>change('privacy',false),'eye','secondary full'));
    else if(!state.log?.length)pane.append(div('empty',icon('log'),para(t('emptyLog'))));
    else for(const line of state.log)pane.append(para(line,'log'));
    return [titleRow(t('log'),()=>go('settings')),pane];
}
function guidePage(){
    const list=el('ol','steps');
    for(const key of ['guide1','guide2','guide3','guide4'])list.append(el('li','',t(key)));
    return [titleRow(t('guide'),()=>go('home')),div('pane inset guide',
        div('feature-title',span('icon-box',icon('group')),div('grow',el('h2','',t('getStarted')),para(t('consent')))),
        list,button(t('add'),()=>go('add'),'plus','primary full'))];
}
function context(){
    return {el,div,span,icon,button,tool,para,titleRow,go,send,library,desktop,settings:prefs(),windows:windowsBuild(),mac:macBuild(),
        preview:demo,profiles:accounts(),state,dialog,leaveDialog,confirmAction,toast,route,title,identity,pct,quota,
        detail,date,switchProfile,history:demo?state?.history:recentHistory,chartSettings};
}
function personalize(){
    const account=getAccount(accountId);
    if(!account||prefs().privacy){page='home';return dashboard();}
    return personalizePage(context(),account);
}
function showBanner(){
    root.querySelector(':scope > .alert')?.remove();
    if(!visibleError&&!visibleNotice)return;
    const drift=loginDiffers(visibleError)&&state&&!state?.locked&&!prefs().privacy;
    const stillRunning=/Codex is still running|quit Codex manually|could not close Codex/i.test(visibleError);
    const fromCodex=desktop&&/running under Desktop/i.test(visibleError);
    const text=drift?t('identityDrift'):stillRunning?t('quitFirst'):fromCodex?t('startIndependently'):visibleError||visibleNotice;
    const banner=alertBox(text,visibleError?'error':'notice');
    if(drift)banner.querySelector('.grow').append(registerCurrent());
    banner.setAttribute('role',visibleError?'alert':'status');
    banner.append(tool('close',()=>{visibleError='';visibleNotice='';banner.remove();},'close'));
    const header=root.querySelector(':scope > header');
    if(header)header.after(banner);
    else root.prepend(banner);
}
function draw(){
    if(pending)return;
    const config=prefs();
    setLanguage(config.language);
    document.documentElement.dataset.theme=config.theme;
    document.title=projectName+(desktop?' · '+(macBuild()?'macOS':'Windows'):'')+(demo?' · '+t('demo'):'');
    if(target&&!demo&&!state?.locked&&!state?.busy&&featureSet()){
        const [,next,id]=target;
        target=null;
        if(!config.privacy&&getAccount(id)){page=next;originPage='home';accountId=id;}
    }
    const ui=context();
    const current=state?(state.locked?'locked':page):'welcome';
    viewWidth();
    root.dataset.page=current;
    root.dataset.layout=config.layout||'comfortable';
    root.dataset.next=String(featureSet());
    root.dataset.frost=String(!!config.glass||!!config.blur);
    root.style.setProperty('--glass',Math.min(60,config.glass||0)+'%');
    root.style.setProperty('--blur',Math.min(24,config.blur||0)+'px');
    const pages={home:dashboard,manage:managePage,detail:detailPage,add:addPage,login:loginPage,settings:settingsPage,
        log:logPage,welcome,personalize,guide:guidePage,...vaultViews(ui),...trendViews(ui)};
    const [header, ...content]=(pages[current]||dashboard)();
    const start=header.classList.contains('desktop-start');
    root.classList.toggle('starting',start);
    const rail=!start&&featureSet()&&!state.locked&&!state.busy&&current!=='login'&&(current!=='home'||wide());
    root.dataset.rail=String(rail);
    if(rail)header.prepend(workspaceNav());
    root.replaceChildren(header);
    showBanner();
    root.append(...content.filter(Boolean));
    switchFlash=false;
    if(!demo&&!state?.locked&&featureSet()&&(page==='usage'||page==='home'&&(wide()||config.layout==='dashboard'))&&accounts().length)
        loadHistory();
    if(!demo&&!state?.locked&&state?.accounts&&shortcut&&!state.busy){
        const requested=shortcut;shortcut='';
        const choice=requested==='smart'?rankAccounts(accounts())[0]:
            ['1','2','3'].includes(requested)?accounts().find(a=>a.style?.slot===Number(requested)&&!a.active):null;
        if(choice)queueMicrotask(()=>{if(!state?.locked&&choice===getAccount(choice.id))switchProfile(choice,true);});
        else toast(t('shortcutMiss'));
    }
    const list=document.querySelector('.dashboard');
    if(list)list.scrollTop=scroll;
    document.querySelector('.pane')?.addEventListener('scroll',event=>{
        if(event.target.classList.contains('dashboard'))scroll=event.target.scrollTop;
    },{passive:true});
}
document.addEventListener('keydown',e=>{
    if(pending||dialog.open||e.isComposing)return;
    if(e.key==='Escape'&&page!=='home'&&page!=='login'){
        e.preventDefault();
        go(page==='detail'?originPage:page==='personalize'?'detail':['diagnostics','log','security'].includes(page)?'settings':'home');
    }
    if(e.key==='/'&&!e.ctrlKey&&!e.altKey&&!e.metaKey&&!['INPUT','SELECT'].includes(e.target.tagName)){
        const field=document.querySelector('input[type=search]');
        if(field){e.preventDefault();field.focus();}
    }
});
function viewWidth(){
    document.documentElement.dataset.view=sideMode?'side':wide()?'desk':modeView==='dashboard'||location.pathname.endsWith('/dashboard.html')?'tab':'popup';
}
large.addEventListener('change',()=>{
    viewWidth();
    if(!pending&&!dialog.open&&page==='home')draw();
});
// Fragment-only navigation reuses the live dashboard. Scrub the ID on
// that path too, and never discard a draft or a pending confirmation.
window.addEventListener('hashchange',()=>{
    if(modeView!=='dashboard'||!location.hash)return;
    const next=dashboardTarget();
    try{history.replaceState(null,'',location.pathname+location.search);}catch{return;}
    if(!next||pending||dialog.open||demo||state?.busy||state?.locked||!featureSet()||
        prefs().privacy||!['home','detail','usage','calendar','smart'].includes(page))return;
    target=next;send('status');
});
dialog.addEventListener('cancel',e=>{e.preventDefault();leaveDialog();});
function refreshClocks(){
    if(document.hidden)return;
    const now=Date.now();
    for(const node of root.querySelectorAll('.countdown')){
        const text=countdownText(node.dateTime);
        if(node.textContent!==text)node.textContent=text;
    }
    for(const node of root.querySelectorAll('.reset-clock')){
        node.parentElement.classList.toggle('due',Date.parse(node.dateTime)<=now);
    }
    for(const node of root.querySelectorAll('.billing-source'))refreshSource(node);
}
document.addEventListener('visibilitychange',()=>{
    refreshClocks();
    if(!demo&&featureSet()&&!document.hidden)refreshPrivate();
});
if(channel)channel.onmessage=()=>{if(!demo)refreshPrivate();};
extension?.onMessage?.addListener((m,sender)=>{
    if(demo||!state||sender?.id!==extension.id)return;
    if(desktop&&m?.event==='refreshed'){refreshPrivate();return;}
    if(m?.event!=='locked')return;
    visibleError='';setLocked(state);setPending('');draw();refreshPrivate();
});
setInterval(()=>{
    if(!demo&&state?.security?.pin&&!state.locked)refreshPrivate();
},12000);
setInterval(refreshClocks,10000);
setInterval(()=>{
    if(document.hidden)return;
    if(!demo&&featureSet()&&state?.settings?.monitor&&!state?.locked)refreshPrivate();
},30000);
setLanguage('system');
if(demo){setPending('');draw();}
else send('status');
