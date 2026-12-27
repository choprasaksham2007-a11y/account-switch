// Secrets live only in the form until submission. The native connector owns
// verification, backup encryption and the Windows prompt. No browser storage.
import {t} from './locale.js';

export function vaultViews(ui){
    const {el,div,span,icon,button,tool,para,titleRow,go,send,windows,preview,profiles,state,dialog,leaveDialog,confirmAction,toast,route}=ui;
    const security=state?.security||{};
    const mac=ui.mac;
    const enabled=(windows||mac&&state?.capabilities?.macProtection)&&!preview&&!!state?.security;
    const protection=mac?'keychainHelp':'encryptHelp';
    const row=(title,value)=>div('line',span('muted',title),span('value',value));
    const frame=(key,child)=>[titleRow(t(key),()=>go('settings')),child];
    const section=k=>el('h2','section-label',t(k));
    const proceed=(title,help,action,accept=title,danger=false)=>confirmAction({
        heading:t(title),body:t(help),accept:t(accept),danger,confirm:action
    });
    function secret(kind,caption){
        const input=el('input','edit-note');
        Object.assign(input,{type:'password',autocomplete:'new-password',spellcheck:false,required:true});
        input.setAttribute('autocorrect','off');input.setAttribute('autocapitalize','off');
        input.setAttribute('data-lpignore','true');input.setAttribute('data-1p-ignore','true');
        if(kind==='pin'){input.inputMode='numeric';input.maxLength=12;}
        if(kind==='erase'){input.type='text';input.autocomplete='off';input.placeholder='ERASE';input.maxLength=5;}
        input.oninput=()=>input.setCustomValidity('');
        const label=el('label','text-control',span('',t(caption)),input);
        return {input,label};
    }
    function credentials(action){
        if(!enabled||dialog.open)return;
        const isBackup=['export','restore'].includes(action),isWipe=action==='wipe',danger=isWipe||action==='disablepin';
        const description={enablepin:'pinHint',changepin:'pinHint',disablepin:mac?'removePinMac':'removePinHint',
            export:'backupHint',restore:'restoreHint',wipe:'wipeHint'}[action];
        const title=isWipe?'wipe':action;
        const heading=el('h2','',t(title));heading.id='dialog-title';
        const form=el('form','secure-form');
        form.autocomplete='off';form.noValidate=true;
        form.append(para(t(description),'dialog-body'));
        const fields={};
        const add=(name,kind,cap)=>{
            const {input,label}=secret(kind,cap);
            fields[name]=input;form.append(label);
        };
        if(action==='changepin')add('oldPin','pin','currentPin');
        if(isBackup){
            add('password','password','password');
            if(action==='export')add('repeat','password','repeatPassword');
        }else if(!isWipe||security.pin)add('pin','pin',action==='disablepin'||isWipe?'currentPin':'newPin');
        if(['enablepin','changepin'].includes(action))add('repeat','pin','repeatPin');
        if(isWipe)add('phrase','erase','eraseConfirm');
        const accept=button(t(title),null,'',danger?'danger':'primary');
        accept.type='submit';
        const cancel=button(t('cancel'),leaveDialog,'','plain');
        cancel.autofocus=true;
        const err=para('','input-error');err.setAttribute('role','alert');
        form.append(err,div('confirm-actions',cancel,accept));
        function invalid(field,label){
            field.focus();err.textContent=t(label);
        }
        form.onsubmit=e=>{
            e.preventDefault();
            const data={confirmed:true};
            for(const f of ['pin','oldPin'])if(fields[f]){
                if(!/^[0-9]{6,12}$/.test(fields[f].value))return invalid(fields[f],'badPin');
                data[f]=fields[f].value;
            }
            if(fields.password){
                const value=fields.password.value;
                if(Array.from(value).length<12||new TextEncoder().encode(value).length>256)return invalid(fields.password,'badPass');
                data.password=value;
            }
            if(fields.repeat&&fields.repeat.value!==(data.password??data.pin))return invalid(fields.repeat,'mismatch');
            if(fields.phrase&&fields.phrase.value!=='ERASE')return invalid(fields.phrase,'eraseConfirm');
            for(const input of Object.values(fields))input.value='';
            leaveDialog();
            if(isWipe)send('wipe',data,'home');
            else send(isBackup?'backup':'security',{action,...data},action==='restore'?'home':'security');
        };
        dialog.replaceChildren(heading,form);dialog.showModal();
    }
    function lockScreen(){
        const {label,input}=secret('pin','pinTitle');
        const arrow=button(t('unlock'),null,'arrow','primary full');arrow.type='submit';
        const form=el('form','unlock-form',label,arrow);
        form.autocomplete='off';
        const hello=button(t('helloUnlock'),()=>send('security',{action:'hello-unlock',confirmed:true},'home'),'fingerprint','secondary full');
        if(windows&&security.hello)form.append(hello);
        form.onsubmit=e=>{
            e.preventDefault();
            if(!/^[0-9]{6,12}$/.test(input.value)){
                input.setCustomValidity(t('badPin'));input.reportValidity();return;
            }
            const pin=input.value;input.value='';
            send('security',{action:'unlock',pin,confirmed:true},'home');
        };
        const head=el('header','brand',icon('lock'),el('h1','grow','Account Switcher'));
        const pane=div('pane inset lock-screen',span('lock-mark',icon('lock')),el('h2','',t('locked')),form);
        queueMicrotask(()=>{if(input.isConnected)input.focus({preventScroll:true});});
        return [head,pane];
    }
    function securityPage(){
        const page=div('pane inset protection');
        const act=(title,run,ico='lock',secondary=false)=>{
            const control=button(t(title),run,ico,'full '+(secondary?'secondary':'primary'));
            control.disabled=!enabled;
            return control;
        };
        if(!enabled)page.append(para(t(preview?'fake':'windowsOnly'),'notice-text'));
        page.append(section('localSecurity'));
        if(security.encrypted){
            page.append(div('safe-state',icon('privacy'),el('h3','',t('encrypted'))));
        }else page.append(act('encrypt',()=>proceed('encrypt',protection,()=>send('security',{action:'encrypt',enabled:true,confirmed:true}))));
        page.append(para(t(protection)));
        if(!security.pin){
            const pin=act('enablepin',()=>credentials('enablepin'),'key',true);
            pin.disabled=!enabled||!security.encrypted;
            page.append(pin,para(t('pinHint')));
        }else{
            const lock=act('lock',()=>send('security',{action:'lock',confirmed:true},'home'));
            page.append(lock,div('button-pair',
                button(t('changepin'),()=>credentials('changepin'),'key','link'),
                button(t('disablepin'),()=>credentials('disablepin'),'','delete')));
            const idle=el('select');
            const levels=[...new Set([1,3,5,10,15,30,60,90,120,security.idleMinutes||15])].sort((a,b)=>a-b);
            for(const value of levels)idle.append(new Option(value+' '+t('minutes'),String(value),false,value===security.idleMinutes));
            idle.disabled=!enabled;idle.name='idleMinutes';
            idle.onchange=()=>send('security',{action:'idle',minutes:Number(idle.value),confirmed:true});
            page.append(el('label','preference',span('grow',t('idle')),idle));
            if(windows){
                const face=el('input');
                Object.assign(face,{type:'checkbox',name:'hello',checked:!!security.hello,disabled:!enabled});
                face.setAttribute('role','switch');
                face.onchange=()=>{
                    const checked=face.checked;face.checked=!!security.hello;
                    proceed('hello','helloHelp',()=>send('security',{action:'hello',enabled:checked,confirmed:true}),checked?'turnOn':'off');
                };
                page.append(el('label','preference',span('grow',t('hello')),face),para(t('helloHelp')));
            }
        }
        const exportButton=act('export',()=>credentials('export'),'download',true);
        const restoreButton=act('restore',()=>credentials('restore'),'upload',true);
        restoreButton.disabled=!enabled||profiles.length!==0;
        exportButton.disabled=!enabled||!profiles.length;
        const path=mac?'~/Library/Application Support/Account Switch/data/backups/Account-Switch.asbackup':
            String.raw`%LOCALAPPDATA%\Account Switch\data\backups\Account-Switch.asbackup`;
        page.append(section('backup'),para(t('backupHint')),el('code','backup-path',path),
            exportButton,restoreButton,para(t('restoreHint')));
        const wipe=button(t('wipe'),()=>credentials('wipe'),'trash','delete full');
        wipe.disabled=!enabled;
        page.append(section('wipe'),para(t('wipeHint')),wipe);
        return frame('security',page);
    }
    function diagnostics(){
        const record=state.diagnostics;
        const panel=div('pane inset connection-pane');
        const check=ui.desktop?'desktopCheck':'diagnostics';
        panel.append(div('feature-title',span('icon-box',icon('pulse')),div('grow',
            el('h2','',t(ui.desktop?(mac?'desktopMac':'desktopApp'):'connector')),para(t(ui.desktop?'reportHint':'repairHint')))));
        if(preview||!record)panel.append(para(t(preview?'fake':'failed'),'notice-text'));
        else{
            const safe={};
            const fields=ui.desktop?['version','cli','desktop','data','protected','backup']:
                ['version','cli','desktop','registered','origin','data','protected','backup','companion','hosted'];
            for(const k of fields){
                if(k==='version'){
                    const v=String(record.version||state.version);
                    safe[k]=/^\d+\.\d+\.\d+$/.test(v)?v:'—';
                }else if(typeof record[k]==='boolean')safe[k]=record[k];
                else continue;
                panel.append(row(t(ui.desktop&&k==='version'?'desktopVersion':'d'+k),k==='version'?safe[k]:t(safe[k]?'yes':'no')));
            }
            const report=()=>{
                const file=new Blob([JSON.stringify(safe,null,2)],{type:'application/json'});
                const a=el('a');a.href=URL.createObjectURL(file);
                a.download='account-switch-check.json';a.click();
                setTimeout(()=>URL.revokeObjectURL(a.href),5000);
            };
            if(ui.desktop){
                const summary=el('textarea','check-results');
                summary.readOnly=true;
                summary.setAttribute('aria-label',t(check));
                summary.value=JSON.stringify(safe,null,2);
                summary.hidden=true;
                panel.append(button(t('selectReport'),()=>{
                    summary.hidden=false;
                    summary.focus();
                    summary.select();
                },'log','link menu'),summary);
            }else panel.append(button(t('report'),report,'download','link menu'),para(t('reportHint')));
        }
        if(!preview)panel.append(button(t(check),()=>send('diagnostics',{},'diagnostics'),'refresh','secondary full'));
        if(!ui.desktop&&enabled)panel.append(button(t('repair'),()=>proceed('repair','repairHint',()=>send('repair',{confirmed:true},'settings')),'controls','secondary full'));
        return frame(check,panel);
    }
    return {security:securityPage,locked:lockScreen,diagnostics};
}
