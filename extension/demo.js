// Fictional, in-memory profiles only. No native calls or browser storage.
import {t} from './locale.js';
import {defaultStyle,scenes} from './photos.js';
let sequence=0;
export function demoState(defaults,desktop=false){
    const now=Date.now();
    const date=hours=>new Date(now+hours*3600000).toISOString();
    function sample(name,email,note,plan,five,weekly,hours,days,wallpaper,folder,extra={}){
        return {id:'preview-'+(++sequence),name,email,note,plan,provider:'codex',
            style:{...defaultStyle,folder,accent:scenes[wallpaper]?.accent||'#5861CC',hasWallpaper:!!wallpaper,
                hasAvatar:false,overlay:!!wallpaper,matchTheme:!!wallpaper,
                intensity:({summit:22,tide:15,dune:32})[wallpaper]||defaultStyle.intensity},
            pictures:{wallpaper:scenes[wallpaper]?.src||null},
            updatedAt:date(0),usage:{five,weekly,resetFive:date(hours),resetWeekly:date(days*24),resets:2,credits:'12.50'},...extra};
    }
    const accounts=[
        sample('Maya Chen','maya@studio.example','Design studio','Team',82,64,2.2,3,'summit','Studio',
            {active:true,validUntil:date(18*24),snapshotCheckedAt:date(-36)}),
        sample('Alex Morgan','alex@example.com','Personal','Plus',96,87,4,5,'tide','Home',
            {previous:true,pinned:true,validUntil:date(9*24),snapshotCheckedAt:date(-60)}),
        sample('Noah Singh','noah@lab.example','Research','Pro',38,21,1,6,'dune','Studio',
            {validUntil:date(22*24),snapshotCheckedAt:date(-48)}),
        sample('Lena Ortiz','lena@studio.example','Studio CLI','',74,53,2,4,'','Studio',
            {provider:'antigravity',active:true,usage:{five:74,weekly:53,resetFive:date(2),resetWeekly:date(98),
                groups:[{name:'Gemini',five:74,weekly:53,resetFive:date(2),resetWeekly:date(98)},
                    {name:'Claude',weekly:49,resetWeekly:date(24)}]}})
    ];
    const samples=[],switches=[];
    for(const [idx,a] of accounts.entries()){
        if(a.provider!=='codex')continue;
        for(let step=30*24;step>=0;step--){
            const age=step*3600000;
            const cycle=(period,end)=>Date.parse(end)-Math.floor((Date.parse(end)-now+age-1)/period)*period;
            const resetFive=cycle(18_000_000,a.usage.resetFive);
            const resetWeekly=cycle(604_800_000,a.usage.resetWeekly);
            const phase=Math.floor((resetFive-now)/18_000_000);
            const base=59+26*Math.sin(phase*.52+idx);
            const five=resetFive===Date.parse(a.usage.resetFive)?
                Math.min(100,a.usage.five+step*[7,4,14][idx]):
                Math.round(100-base*(1-(resetFive-now+age)/18_000_000));
            const weekly=resetWeekly===Date.parse(a.usage.resetWeekly)?
                Math.min(100,Math.round(a.usage.weekly+(100-a.usage.weekly)*age/(604_800_000-(resetWeekly-now)))):
                Math.round(100-73*(1-(resetWeekly-now+age)/604_800_000));
            samples.push({id:a.id,at:date(-step),five,weekly,resetFive:new Date(resetFive).toISOString(),resetWeekly:new Date(resetWeekly).toISOString()});
        }
    }
    for(const [i,h] of [2,13,35,52].entries())switches.push({at:date(-h),id:accounts[i%3].id,ms:1840+i*120});
    return {version:'0.4.3',platform:'preview',settings:{keepReaders:false,directUsage:false,liveBilling:false,checkReleases:false,hideOnClose:false,...defaults,showFive:true},log:[],accounts,
        capabilities:{nativeDesktop:desktop,readerPool:true,billing:true,zeroOpacity:true,startup:desktop,updates:desktop,macProtection:true},startup:false,
        security:{locked:false,pin:false,encrypted:false,hello:false,idleMinutes:15},history:{samples,switches}};
}
export function simulate(state,request){
    const {op,id,provider}=request;
    const profile=state.accounts.find(a=>a.id===id);
    const now=new Date().toISOString();
    function checkSubscription(a){
        if(!a||a.provider!=='codex'||!state.settings.liveBilling)return;
        a.subscription={active:true,plan:a.plan||'Free',checkedAt:now,delinquent:false,
            validUntil:a.validUntil||null,willRenew:a.plan?a.plan!=='Plus':null};
    }
    switch(op){
    case 'settings':state.settings={...request.settings};break;
    case 'subscription':checkSubscription(profile);break;
    case 'startup':state.startup=request.enabled;break;
    case 'checkrelease':state.release={version:state.version,newer:false,checkedAt:now};break;
    case 'refresh':
        for(const a of state.accounts)if(!id||id===a.id){
            a.updatedAt=now;
            checkSubscription(a);
            if(a.usage)state.history.samples.push({id:a.id,at:now,...a.usage});
        }
        break;
    case 'history':return {ok:true,state:{history:state.history}};
    case 'style':
        if(!profile)return {ok:false,error:t('failed')};
        profile.pictures??={};
        for(const field of ['wallpaper','avatar'])if(field in request)profile.pictures[field]=request[field]||null;
        profile.style={...request.style,hasWallpaper:!!profile.pictures.wallpaper,hasAvatar:!!profile.pictures.avatar};
        break;
    case 'note':profile.note=request.note;break;
    case 'pin':profile.pinned=request.pinned;break;
    case 'move':{
        const target=state.accounts.findIndex(a=>a.id===request.to&&a.provider===profile.provider);
        if(target<0)return {ok:false,error:t('failed')};
        state.accounts.splice(state.accounts.indexOf(profile),1);
        state.accounts.splice(target,0,profile);
        break;
    }
    case 'switch':
        if(request.confirmed){
            for(const a of state.accounts)if(a.provider===profile.provider){
                a.previous=Boolean(a.active);a.active=a.id===id;
            }
            state.history.switches.unshift({at:now,id:profile.id,ms:0});
        }
        break;
    case 'remove':
        if(!profile.active&&request.confirmed)state.accounts.splice(state.accounts.indexOf(profile),1);
        break;
    case 'login':
    case 'register':{
        const num=++sequence;
        state.accounts.push({id:'preview-'+num,provider,name:'Demo '+num,email:'profile'+num+'@example.com',updatedAt:now,
            style:{...defaultStyle},usage:{five:94,weekly:75},active:!state.accounts.some(a=>a.active&&a.provider===provider)});
        break;
    }
    case 'status':return {ok:true,state};
    default:return {ok:true,state,message:t('actionOnly')};
    }
    state.log.unshift(now+' · '+t('demo')+' · '+op);
    return {ok:true,state};
}
