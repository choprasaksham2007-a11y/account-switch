// Display only real, known snapshots in a live installation. All demo history
// and sample switches come from demo.js.
import {t} from './locale.js';
import {aggregate,forecast,rankAccounts,visibleHealth} from './insights.js';

const trendWindows={five:['five','resetFive'],weekly:['weekly','resetWeekly'],thirty:['thirty','resetThirty']};
const trendDate=(value,options)=>new Intl.DateTimeFormat(document.documentElement.lang,options).format(new Date(value));
const localDay=when=>{
    const d=new Date(when);
    return [d.getFullYear(),d.getMonth()+1,d.getDate()].join('-');
};
export function countdownText(at){
    const diff=Date.parse(at)-Date.now();
    if(!Number.isFinite(diff))return '—';
    if(diff<=0)return t('due');
    const min=Math.ceil(diff/60000);
    const parts=[];
    const unit=(n,name)=>new Intl.NumberFormat(document.documentElement.lang,
        {style:'unit',unit:name,unitDisplay:'narrow'}).format(n);
    if(min>=1440)parts.push(unit(Math.floor(min/1440),'day'));
    if(min>=60&&min%1440>=60)parts.push(unit(Math.floor(min/60)%24,'hour'));
    if(min<1440&&min%60)parts.push(unit(min%60,'minute'));
    return parts.join(' ');
}
export function countdownNode(at){
    const tag=document.createElement('time');
    tag.dateTime=at;tag.className='countdown';tag.textContent=countdownText(at);
    tag.title=trendDate(at,{dateStyle:'medium',timeStyle:'short'});
    return tag;
}

function bucketReadings(samples,id,windowName,scale){
    const days={day:1,week:7,month:30}[scale];
    const bins={day:24,week:28,month:30}[scale];
    const end=Date.now(),start=end-days*86400000;
    const length=(end-start)/bins;
    const points=new Array(bins).fill(null);
    for(const sample of samples){
        const at=Date.parse(sample.at);
        const value=sample[windowName];
        if(sample.id!==id||!Number.isFinite(value)||!Number.isFinite(at)||at<start||at>end)continue;
        const bin=Math.min(bins-1,Math.floor((at-start)/length));
        if(!points[bin]||points[bin].at<at)points[bin]={at,value:Math.max(0,Math.min(100,value)),index:bin};
    }
    return {start,end,points};
}
function plot(ui,samples,account,windowName,scale,mini){
    const {el,div,span,para,pct,date}=ui;
    const {points,start,end}=bucketReadings(samples,account.id,windowName,scale);
    const visible=points.filter(Boolean);
    if(!visible.length)return div('plot-empty',para(t('noHistory')));
    const grid=div('plot'+(mini?' mini':''));
    const svg=(name,attrs={})=>{
        const n=document.createElementNS('http://www.w3.org/2000/svg',name);
        for(const [k,v] of Object.entries(attrs))n.setAttribute(k,v);
        return n;
    };
    const height=mini?110:200,width=mini?300:560;
    const graph=svg('svg',{viewBox:'0 0 '+width+' '+(height+8),preserveAspectRatio:'none','aria-hidden':'true'});
    const xFor=i=>5+i/(points.length-1)*(width-10);
    const yFor=v=>4+(1-v/100)*height;
    const line=svg('path',{fill:'none',stroke:'currentColor','stroke-linejoin':'round','stroke-linecap':'round',
        'stroke-width':mini?1.8:2.2,'vector-effect':'non-scaling-stroke'});
    let d='',fill='',began=null;
    const hint=el('output','plot-tip');
    const bars=div('graph-keys');
    for(const [i,p] of points.entries()){
        if(!p)continue;
        const x=xFor(i),y=yFor(p.value);
        if(!points[i-1]){
            began=x;
            fill+=' M'+x+' '+yFor(0);
        }
        d+=(points[i-1]?' L':' M')+x+' '+y;
        fill+=' L'+x+' '+y;
        if(!points[i+1])fill+=' L'+x+' '+yFor(0)+' L'+began+' '+yFor(0)+' Z';
        const key=el('span','graph-key');
        key.textContent=pct(p.value);
        key.style.left=x/width*100+'%';
        key.style.width=(100/points.length)+'%';
        const text=date(p.at)+' · '+pct(p.value);
        key.setAttribute('role','img');
        key.setAttribute('aria-label',text);
        key.tabIndex=bars.childElementCount?-1:0;
        const show=()=>{
            hint.textContent=text;hint.hidden=false;
            hint.style.left=Math.max(0,Math.min(100,100*x/width))+'%';
            hint.className='plot-tip '+(x<width*.35?'start':x>width*.65?'end':'');
        };
        key.onpointerenter=show;key.onpointerleave=()=>hint.hidden=true;
        key.ontouchstart=show;
        key.onfocus=show;key.onblur=()=>hint.hidden=true;
        key.onkeydown=e=>{
            const target={ArrowLeft:key.previousElementSibling,ArrowRight:key.nextElementSibling,
                Home:bars.firstElementChild,End:bars.lastElementChild}[e.key];
            if(!target)return;
            e.preventDefault();key.tabIndex=-1;target.tabIndex=0;target.focus({preventScroll:true});
        };
        bars.append(key);
    }
    const defs=svg('defs'),gradient=svg('linearGradient',{id:'plot-fill',x1:'0%',y1:'0%',x2:'0%',y2:'100%'});
    gradient.append(svg('stop',{offset:0,'stop-color':'currentColor','stop-opacity':.22}),svg('stop',{offset:1,'stop-color':'currentColor','stop-opacity':.02}));
    defs.append(gradient);graph.append(defs);
    line.setAttribute('d',d);
    graph.append(svg('path',{d:fill,fill:'url(#plot-fill)'}),line);
    for(const p of visible){
        if(points[p.index-1]&&p!==visible.at(-1)&&points[p.index+1])continue;
        graph.append(svg('circle',{cx:xFor(p.index),cy:yFor(p.value),r:mini?3:4,fill:'currentColor',stroke:'var(--panel)','stroke-width':1.3}));
    }
    const chart=div('graph-inner',graph,bars);
    for(const value of [100,50,0]){
        const tick=span('graph-tick',value+'%');
        tick.style.top=yFor(value)/(height+8)*100+'%';chart.append(tick);
    }
    hint.hidden=true;
    chart.append(hint);
    const xOptions=scale==='day'?{hour:'2-digit',minute:'2-digit',hourCycle:'h23'}:{month:'short',day:'numeric'};
    const axis=div('x-axis',...[start,(start+end)/2,end].map(when=>span('',trendDate(when,xOptions))));
    const readings=el('details','readings',el('summary','',t('details')));
    for(const p of visible.slice().reverse())readings.append(div('line',span('muted',date(p.at)),span('value',pct(p.value))));
    grid.append(chart,axis,!mini?readings:document.createTextNode(''));
    grid.setAttribute('aria-label',t('limitHistory')+' · '+t(trendWindows[windowName][0])+' · '+pct(visible.at(-1).value));
    return grid;
}

export function trendViews(ui){
    const {el,div,span,icon,button,tool,para,go,send,profiles,title,identity,pct,quota,detail,date,switchProfile,titleRow,settings,history,preview}=ui;
    const codex=profiles.filter(a=>a.provider==='codex');
    const active=codex.find(a=>a.active)||codex[0];
    const choices=rankAccounts(profiles);
    const samples=history?.samples||[];
    const pairs=a=>Object.entries(trendWindows).filter(([key])=>Number.isFinite(a?.usage?.[key]));
    function heading(label,open){
        return div('stat-heading',el('h2','grow',t(label)),open&&button(t('learnMore'),open,'arrow','more',true));
    }
    function summaries(){
        const stats=aggregate(profiles);
        const area=div('summary-list');
        for(const [key,[k]] of Object.entries(trendWindows)){
            const sample=stats[key];
            if(!sample?.count)continue;
            const bar=el('progress');bar.max=100;bar.value=sample.average;
            bar.setAttribute('aria-label',t(k));
            area.append(div('summary-metric',span('muted',t(k)),el('strong','',pct(sample.average)),bar,
                span('hint',sample.count+' '+t('ofProfiles'))));
        }
        if(!area.childElementCount)area.append(para(t('unavailable')));
        return div('stat-block summaries',heading('allUsage'),area,para(t('meanHint')));
    }
    function card(a,rank=0){
        const choose=button('',()=>detail(a),'','winning-title');
        choose.append(identity(a));
        const row=div('smart-account',div('smart-title',rank&&span('rank-num',String(rank).padStart(2,'0'))||null,choose,
            button(t('switchAct')+' · '+title(a),()=>switchProfile(a),'switch','quick',true)),quota(a,true));
        if(!settings.privacy&&settings.liveBilling&&a.subscription?.delinquent===true)
            row.append(button(t('billingDue'),()=>detail(a),'warning','smart-caution'));
        return row;
    }
    function recommend(){
        const best=choices[0];
        return div('stat-block recommend',div('stat-heading',icon('spark'),el('h2','grow',t('best')),
            tool('learnMore',()=>go('smart'),'arrow','more summary-link')),
            best?card(best):para(t('noBest')));
    }
    function smart(){
        const area=div('pane inset smart-page',div('feature-title',span('icon-box',icon('spark')),
            div('grow',el('h2','',t('ranking')),para(t('smartHelp')))));
        for(const [i,a] of choices.entries())area.append(card(a,i+1));
        if(!choices.length)area.append(div('empty',icon('info'),para(t('noBest'))));
        const rest=codex.filter(a=>!a.active&&!choices.includes(a));
        if(rest.length){
            area.append(el('h3','section-label',t('health')));
            for(const a of rest){
                const b=button('',()=>detail(a),'','status-summary');
                const status=visibleHealth(a,settings.privacy);
                b.append(identity(a),span('health '+status,t(status)),icon('chevron'));
                area.append(b);
            }
        }
        return [titleRow(t('smart'),()=>go('home')),area,
            el('footer','',button(t('refresh'),()=>send('refresh'),'refresh','secondary'),button(t('add'),()=>go('add'),'plus','primary'))];
    }
    function resetEvents(){
        const events=[];
        for(const a of codex){
            for(const [key,[k,r]] of pairs(a)){
                const at=a.usage[r];
                if(Date.parse(at)>Date.now()&&!a.error)events.push({at,key,k,a,day:localDay(at)});
            }
        }
        return events.sort((p,q)=>Date.parse(p.at)-Date.parse(q.at));
    }
    function eventList(events,limit=0,empty='noResets'){
        const list=div('event-list');
        for(const {at,k,a} of (limit?events.slice(0,limit):events)){
            const b=button('',()=>detail(a),'','reset-event');
            const d=new Date(at);
            const stamp=div('day-stamp',span('',trendDate(at,{month:'short'})),el('b','',d.getDate()));
            b.append(stamp,div('grow',span('clip',title(a)),span('sub',t(k)+' · '+trendDate(at,{hour:'2-digit',minute:'2-digit',hourCycle:'h23'}))),
                countdownNode(at));list.append(b);
        }
        if(!list.childElementCount)list.append(para(t(empty)));
        return list;
    }
    function next(){
        return div('stat-block next-list',heading('nextResets',()=>go('calendar')),eventList(resetEvents(),3));
    }
    function calendarBlock(){
        const events=resetEvents();
        let selected='',month=new Date();
        month.setDate(1);
        const panel=div('stat-block calendar');
        function show(action=0,focus=''){
            month.setMonth(month.getMonth()+action);
            if(action)selected='';
            const dateHeading=el('h2','grow',trendDate(month,{month:'long',year:'numeric'}));
            const head=div('stat-heading',dateHeading,tool('previousMonth',()=>show(-1,'.icon-back'),'back'),
                button(t('today'),()=>{month=new Date();month.setDate(1);selected=localDay(Date.now());show(0,'.stat-heading .link');},'','link'),
                tool('nextMonth',()=>show(1,'.icon-arrow'),'arrow'));
            const matrix=div('day-grid');
            const lang=document.documentElement.lang;
            const start=new Intl.Locale(lang).weekInfo?.firstDay??1;
            for(let i=0;i<7;i++)matrix.append(span('weekday',trendDate(new Date(2026,2,1+i+start%7),{weekday:'narrow'})));
            const d=new Date(month);
            const day=localDay(Date.now());
            for(let i=0;i<(month.getDay()-start+7)%7;i++)matrix.append(span('empty-day'));
            while(d.getMonth()===month.getMonth()){
                const stamp=localDay(d),matches=events.filter(e=>e.day===stamp);
                const elm=button(String(d.getDate()),()=>{selected=stamp===selected?'':stamp;
                    show(0,'[data-date="'+stamp+'"]');},'','day-cell');
                elm.dataset.date=stamp;
                elm.setAttribute('aria-pressed',String(selected===stamp));
                elm.setAttribute('aria-label',trendDate(d,{dateStyle:'long'})+' · '+matches.length+' '+t('resets'));
                if(stamp===day)elm.setAttribute('aria-current','date');
                if(matches.length)elm.append(span('day-dot'));
                matrix.append(elm);d.setDate(d.getDate()+1);
            }
            const within=events.filter(e=>selected?e.day===selected:new Date(e.at).getMonth()===month.getMonth()&&new Date(e.at).getFullYear()===month.getFullYear());
            panel.replaceChildren(head,matrix,el('h3','section-label',t('upcoming')),eventList(within,0,selected?'noEvents':'noResets'));
            if(focus)panel.querySelector(focus)?.closest('button')?.focus({preventScroll:true});
        }
        show();return panel;
    }
    function calendar(){
        return [titleRow(t('calendar'),()=>go('home')),div('pane inset calendar-page',calendarBlock())];
    }
    function switchLog(){
        const list=div('stat-block timeline',heading('timeline'));
        const events=[...(history?.switches||[])].sort((a,b)=>Date.parse(b.at)-Date.parse(a.at));
        for(const row of events.slice(0,30)){
            const a=profiles.find(x=>x.id===row.id);
            if(!a)continue;
            const time=Number.isFinite(row.ms)&&row.ms>0?new Intl.NumberFormat(document.documentElement.lang,
                {style:'unit',unit:'second',unitDisplay:'narrow',maximumFractionDigits:2}).format(row.ms/1000):'—';
            list.append(div('timeline-item',icon('switch'),div('grow',span('clip',title(a)),span('sub',date(row.at))),span('time',time)));
        }
        if(list.childElementCount===1)list.append(para(t('emptyTimeline')));
        return list;
    }
    function chart(mini=false){
        const panel=div('stat-block usage-history'+(mini?' small-chart':''));
        const ctrl=ui.chartSettings;
        const account=(!mini&&codex.find(a=>a.id===ctrl.id))||active;
        if(!account)return div('stat-block',para(t('noHistory')));
        const available=pairs(account).map(([k])=>k);
        const key=available.includes(ctrl.window)?ctrl.window:available[0];
        const nav=(name)=>{const select=el('select','select-flat');select.setAttribute('aria-label',t(name));return select;};
        const accountSelect=nav('account');
        accountSelect.name='historyAccount';
        for(const a of codex)accountSelect.append(new Option(title(a),a.id,false,a===account));
        const timeSelect=nav('range');timeSelect.name='historyRange';
        for(const range of ['day','week','month'])timeSelect.append(new Option(t(range),range,false,range===ctrl.scale));
        const tabs=div('trend-tabs');
        const redraw=focusSelector=>{
            const fresh=chart(mini);
            panel.replaceWith(fresh);
            fresh.querySelector(focusSelector)?.focus({preventScroll:true});
        };
        timeSelect.onchange=()=>{ctrl.scale=timeSelect.value;redraw('[name=historyRange]');};
        accountSelect.onchange=()=>{ctrl.id=accountSelect.value;redraw('[name=historyAccount]');};
        for(const option of available){
            const btn=button(t(trendWindows[option][0]),()=>{ctrl.window=option;redraw('.trend-tabs [aria-pressed=true]');},'','');
            btn.setAttribute('aria-pressed',String(option===key));tabs.append(btn);
        }
        panel.append(div('stat-heading',el('h2','grow',t(mini?'analytics':'limitHistory')),
            mini&&button(t('learnMore'),()=>go('usage'),'arrow','more',true)));
        if(!mini)panel.append(accountSelect);
        if(!key){panel.append(para(t('unavailable')));return panel;}
        panel.append(div('chart-controls',tabs,timeSelect));
        if(history===null){panel.append(div('plot-empty',span('spinner')));return panel;}
        panel.append(plot(ui,samples,account,key,ctrl.scale,mini));
        if(!mini){
            const guess=forecast(samples,account,key);
            const note=div('forecast',icon('hourglass'),div('grow',el('h3','',t('outlook')),
                guess?el('strong','',countdownNode(guess.at),' · ',date(guess.at)):null,para(t(guess?'estimate':'moreData'))));
            panel.append(note);
        }
        return panel;
    }
    function side(){
        return div('side-summary',chart(true),next(),recommend());
    }
    function usage(){
        const grid=div('pane inset insights-page');
        if(!codex.length)grid.append(div('empty',icon('chart'),para(t('noHistory')),button(t('add'),()=>go('add'),'plus','primary')));
        else grid.append(div('history-column',summaries(),chart(),switchLog()),div('history-column',calendarBlock()));
        return [titleRow(t('analytics'),()=>go('home')),grid];
    }
    return {usage,side,calendar,smart};
}
