// All artwork stays in the extension or in the selected profile's local store.
// Only decoded raster pixels cross the connector boundary, re-encoded as JPEG.
import {t} from './locale.js';

export const scenes={
    summit:{src:'assets/summit.jpg',accent:'#2457ED'},
    tide:{src:'assets/tide.jpg',accent:'#087F72'},
    dune:{src:'assets/dune.jpg',accent:'#B73C2A'},
    grove:{src:'assets/grove.jpg',accent:'#397346'},
    aurora:{src:'assets/aurora.jpg',accent:'#8251C9'}
};
export const defaultStyle={label:'',folder:'',accent:'#2457ED',slot:0,overlay:false,intensity:8,matchTheme:false};

export function validImage(value,kind){
    const max=kind==='avatar'?42000:600000;
    return typeof value==='string'&&value.length<=max&&/^data:image\/jpeg;base64,\/9j\/[A-Za-z0-9+/]*={0,2}$/.test(value);
}
export function validAccent(value){
    return /^#[0-9a-fA-F]{6}$/.test(value)?value:defaultStyle.accent;
}

export function photoLibrary(getState,isDemo,call){
    const memory=new Map();
    const revision=new Map();
    const keyOf=(a,kind)=>a.id+'-'+kind;
    function invalidate(id){
        for(const k of memory.keys())if(!id||k.startsWith(id+'-')){
            memory.delete(k);
            revision.set(k,(revision.get(k)||0)+1);
        }
        if(!id)revision.clear();
    }
    // Keep a bounded cache. A missing/failed response is eligible for retry.
    async function read(a,kind){
        const key=keyOf(a,kind);
        if(getState()?.locked)return null;
        if(isDemo())return a.pictures?.[kind]||null;
        if(!a.style?.[kind==='avatar'?'hasAvatar':'hasWallpaper'])return null;
        if(memory.has(key))return await memory.get(key);
        if(memory.size>=92)memory.delete(memory.keys().next().value);
        const version=revision.get(key);
        const p=(async()=>{
            const reply=await call({op:'asset',id:a.id,kind});
            const data=reply?.state?.asset;
            if(getState()?.locked||revision.get(key)!==version)return null;
            if(!reply?.ok||!validImage(data,kind))throw Error(t('badPhoto'));
            return data;
        })();
        memory.set(key,p);
        try{return await p;}catch(e){
            if(memory.get(key)===p)memory.delete(key);
            throw e;
        }
    }
    function paint(node,a,kind){
        read(a,kind).then(src=>{
            if(!node.isConnected||!src||getState()?.locked||getState()?.settings?.privacy)return;
            const img=document.createElement('img');
            img.src=src; img.alt=''; img.className='painted-'+kind;
            img.decoding='async';
            img.onerror=()=>img.remove();
            if(kind==='avatar')node.replaceChildren(img);
            else {node.prepend(img);node.classList.add('pictured');}
        }).catch(()=>{}); // Keep the profile label and solid fallback color.
    }
    return {read,paint,invalidate};
}

async function photoFile(file){
    if(!file||!file.size||file.size>16*1024*1024)throw Error(t('badPhoto'));
    const bytes=new Uint8Array(await file.slice(0,16).arrayBuffer());
    const tag=(offset,len)=>String.fromCharCode(...bytes.slice(offset,offset+len));
    const png=bytes[0]===137&&tag(1,7)==='PNG\r\n\x1a\n';
    const jpg=bytes[0]===255&&bytes[1]===216&&bytes[2]===255;
    const webp=tag(0,4)==='RIFF'&&tag(8,4)==='WEBP';
    if(!png&&!jpg&&!webp)throw Error(t('badPhoto'));
    return createImageBitmap(file,{imageOrientation:'from-image'});
}

async function rasterSource(src){
    const img=new Image();
    img.src=src;
    await img.decode();
    return img;
}
function swatchSample(image){
    const canvas=document.createElement('canvas');
    canvas.width=canvas.height=24;
    const g=canvas.getContext('2d',{willReadFrequently:true});
    g.drawImage(image,0,0,24,24);
    const pixels=g.getImageData(0,0,24,24).data;
    const bins=new Map();
    for(let i=0;i<pixels.length;i+=4){
        const rgb=[pixels[i],pixels[i+1],pixels[i+2]];
        const high=Math.max(...rgb),low=Math.min(...rgb);
        const saturation=high-low;
        if(high<45||low>205||pixels[i+3]<80)continue;
        const key=rgb.map(c=>c>>5).join('.');
        const cell=bins.get(key)||{score:0,rgb:[0,0,0],n:0};
        cell.score+=saturation+8;
        cell.n++;
        rgb.forEach((v,j)=>cell.rgb[j]+=v);
        bins.set(key,cell);
    }
    const top=[...bins.values()].sort((a,b)=>b.score-a.score)[0];
    if(!top)return '#2457ED';
    return '#'+top.rgb.map(n=>Math.round(n/top.n).toString(16).padStart(2,'0')).join('');
}

async function jpegImage(input,kind){
    const bitmap=typeof input==='string'?await rasterSource(input):await photoFile(input);
    try{
        const w=bitmap.naturalWidth||bitmap.width, h=bitmap.naturalHeight||bitmap.height;
        if(w<1||h<1||w*h>50_000_000||w>16384||h>16384)throw Error(t('badPhoto'));
        const square=kind==='avatar';
        const sw=square?Math.min(w,h):w,sh=square?sw:h;
        let scale=square?Math.min(1,192/sw):Math.min(1,1600/w,1000/h);
        const canvas=document.createElement('canvas');
        for(let step=0;step<4;step++){
            canvas.width=Math.max(1,Math.round(sw*scale));
            canvas.height=Math.max(1,Math.round(sh*scale));
            const g=canvas.getContext('2d',{alpha:false});
            g.imageSmoothingQuality='high';g.fillStyle='#172541';
            g.fillRect(0,0,canvas.width,canvas.height);
            g.drawImage(bitmap,(w-sw)/2,(h-sh)/2,sw,sh,0,0,canvas.width,canvas.height);
            for(const quality of [.9,.82,.72]){
                const data=canvas.toDataURL('image/jpeg',quality);
                if(validImage(data,kind))return data;
            }
            scale*=.76;
        }
        throw Error(t('badPhoto'));
    }finally{bitmap.close?.();}
}

export function personalizePage(ui,account){
    const {el,div,span,icon,button,tool,para,titleRow,go,library,send,settings,windows,preview,profiles}=ui;
    const codex=account.provider==='codex';
    const draft={...defaultStyle,...account.style};
    const zero=ui.state?.capabilities?.zeroOpacity===true;
    let remembered=draft.intensity||defaultStyle.intensity;
    if(zero&&!draft.intensity)draft.overlay=false;
    const loaded={avatar:null,wallpaper:null};
    const edits={};
    const errors=div('image-errors');
    errors.setAttribute('role','alert');
    const resume=()=>go('detail');
    const cancel=button(t('cancel'),resume,'','secondary');
    const save=button(t('save'),submit,'check','primary');
    const p=div('pane inset style-edit');
    const header=titleRow(t('personalize'),resume);
    const markEdited=()=>p.dataset.edited='true';
    p.addEventListener('input',markEdited);p.addEventListener('change',markEdited);
    const controls={};
    function field(key,limit,value){
        const input=el('input','edit-note');
        Object.assign(input,{type:'text',name:key,value,autocomplete:'off',spellcheck:false});
        input.oninput=()=>{input.value=Array.from(input.value.replace(/[\u0000-\u001f\u007f-\u009f\u202a-\u202e\u2066-\u2069]/g,'')).slice(0,limit).join('');};
        return input;
    }
    const name=field('label',40,draft.label||'');
    const folder=field('folder',28,draft.folder||'');
    name.placeholder=account.note||account.name||t('masked');
    const suggestions=el('datalist');
    suggestions.id='folder-names';folder.setAttribute('list',suggestions.id);
    for(const value of new Set(profiles.map(a=>a.style?.folder).filter(Boolean))){
        suggestions.append(new Option(value,value));
    }
    const color=el('input','color-sample');
    Object.assign(color,{type:'color',name:'accent',value:validAccent(draft.accent)});
    const number=el('select');
    number.name='slot';
    for(const value of [0,1,2,3]){
        const taken=value&&profiles.some(a=>a.id!==account.id&&a.style?.slot===value);
        const opt=new Option(value?String(value):t('off'),String(value),false,draft.slot===value);
        opt.disabled=!!taken;
        number.append(opt);
    }
    const title=(k,child)=>el('label','text-control',span('',t(k)),child);
    const int=el('input');
    Object.assign(int,{type:'range',min:zero?'0':'1',max:'50',step:'1',name:'intensity',value:String(draft.intensity)});
    const contrastHint=para(t('contrastHint'),'warn-text contrast-hint');
    const amount=el('output');
    int.id='image-opacity';amount.htmlFor.value=int.id;
    int.setAttribute('aria-label',t('wallpaper')+' · '+t('intensity'));
    const profile=span('avatar photo-avatar',icon('user'));
    const photo=el('img','style-photo');photo.alt='';
    const smallAvatar=el('img','');smallAvatar.alt='';
    const backdrop=div('wall-preview',photo,div('wall-preview-text',el('h3','',t('previewLine')),div('preview-entry',span(''),icon('arrow'))));
    const previewLabel=span('preview-label',t('preview'));
    const accountName=span('clip',ui.title(account));
    accountName.title=accountName.textContent;
    const previewPane=div('image-simulation',div('preview-caption',accountName,previewLabel),backdrop);
    if(ui.mac){
        previewLabel.textContent=t('wallpaper');
        backdrop.querySelector('.wall-preview-text').remove();
    }
    const chooseAccent=button(t('extract'),async()=>{
        const src=loaded.wallpaper;
        if(!src)return;
        try{
            const source=await rasterSource(src);
            if(!p.isConnected||src!==loaded.wallpaper)return;
            color.value=swatchSample(source);markEdited();renderImage();
        }catch{errors.textContent=t('badPhoto');}
    },'eyedrop','link');
    const hex=span('color-code',color.value);
    const selector=div('scene-list');
    const activePresets=[];
    const progress=div('style-progress');
    let work=0;
    const updateButtons=()=>{
        save.disabled=!!work;
        chooseAccent.disabled=!loaded.wallpaper||!!work;
        for(const item of activePresets)item.disabled=!!work;
        Object.values(controls).forEach(row=>{
            row.clear.disabled=!!work||edits[row.name]===''||(!loaded[row.name]&&!account.style?.[row.name==='avatar'?'hasAvatar':'hasWallpaper']);
            row.open.disabled=!!work;
        });
        progress.replaceChildren(...(work?[span('spinner'),t('loading')]:[]));
    };
    function renderImage(){
        const wall=loaded.wallpaper;
        if(wall)photo.src=wall;else photo.removeAttribute('src');
        photo.hidden=!wall;
        if(loaded.avatar){
            smallAvatar.src=loaded.avatar;profile.replaceChildren(smallAvatar);
        }else profile.replaceChildren(icon('user'));
        for(const img of activePresets)img.setAttribute('aria-pressed',String(img.dataset.preset===loaded.preset));
        const current=controls.wallpaper.thumb;
        if(wall){current.src=wall;current.hidden=false;}
        else {current.removeAttribute('src');current.hidden=true;}
        const shade=validAccent(color.value);
        hex.textContent=shade.toUpperCase();
        profile.style.setProperty('--custom',shade);
        previewPane.style.setProperty('--chosen',draft.matchTheme?shade:'#116553');
        if(!wall&&edits.wallpaper==='')draft.overlay=false;
        toggleOverlay.checked=draft.overlay;
        toggleOverlay.disabled=!wall||!windows;
        int.disabled=!wall||!windows;
        // Turning the switch off remembers the user's setting. Dragging to zero
        // explicitly saves zero on hosts that support it. Neither deletes art.
        int.value=String(zero&&!draft.overlay?0:draft.intensity);
        int.setAttribute('aria-valuetext',int.value+'%');
        int.style.setProperty('--filled',((Number(int.value)-Number(int.min))/(50-Number(int.min))*100)+'%');
        contrastHint.hidden=!draft.overlay||!wall||Number(int.value)<26;
        amount.value=int.value+'%';
        backdrop.style.setProperty('--alpha',ui.mac?'1':String(Number(int.value)/100));
        backdrop.classList.toggle('layer-off',!draft.overlay&&!ui.mac);
        if(!ui.mac)previewLabel.textContent=draft.overlay&&wall?t('preview'):t('preview')+' · '+t('off');
        updateButtons();
    }
    async function operation(task){
        work++;updateButtons();
        try{await task();}
        catch{if(p.isConnected)errors.textContent=t('badPhoto');}
        finally{work--;if(p.isConnected)renderImage();}
    }
    function choose(kind,source,preset=''){
        if(work)return;
        errors.textContent='';
        operation(async()=>{
            const value=await jpegImage(source,kind);
            if(!p.isConnected)return;
            edits[kind]=loaded[kind]=value;markEdited();
            if(kind==='wallpaper'){
                loaded.preset=preset;
                if(preset)color.value=scenes[preset].accent;
            }
        });
    }
    function imageControl(kind){
        const input=el('input');
        Object.assign(input,{type:'file',name:kind,accept:'image/jpeg,image/png,image/webp',hidden:true});
        input.onchange=()=>{
            const source=input.files?.[0];
            if(source)choose(kind,source);
            input.value='';
        };
        const open=button(t('upload'),()=>input.click(),'upload','secondary');
        open.setAttribute('aria-label',t('upload')+' · '+t(kind));
        const clear=button(t('clear'),()=>{
            edits[kind]='';loaded[kind]=null;markEdited();
            if(kind==='wallpaper')loaded.preset='';
            errors.textContent='';renderImage();
        },'','link');
        clear.setAttribute('aria-label',t('clear')+' · '+t(kind));
        const thumb=el('img','picture-sample');thumb.alt='';thumb.hidden=true;
        controls[kind]={name:kind,open,clear,thumb};
        return div('photo-row',input,kind==='avatar'?profile:thumb,el('h3','grow',t(kind)),open,clear);
    }
    function flag(key){
        const box=el('input');Object.assign(box,{type:'checkbox',name:key,checked:!!draft[key],disabled:!windows});
        box.setAttribute('role','switch');
        box.onchange=()=>{
            draft[key]=box.checked;
            if(key==='overlay'&&box.checked&&!draft.intensity)draft.intensity=remembered;
            renderImage();
        };
        return box;
    }
    const toggleOverlay=flag('overlay'),match=flag('matchTheme');
    const labeled=(key,node)=>el('label','preference',span('grow',t(key)),node);
    for(const [key,scene] of Object.entries(scenes)){
        const btn=button('',()=>choose('wallpaper',scene.src,key),'','scene');
        const image=el('img');image.src=scene.src;image.alt='';
        btn.append(image,span('',t(key)),icon('check'));btn.dataset.preset=key;
        selector.append(btn);activePresets.push(btn);
    }
    int.oninput=()=>{
        draft.intensity=Number(int.value);
        if(draft.intensity>0)remembered=draft.intensity;
        if(zero)draft.overlay=draft.intensity>0;
        renderImage();
    };
    color.oninput=renderImage;
    const opacity=el('label','range-field opacity-field',
        span('',t('wallpaper')+' · '+t('intensity')),amount,int,
        span('range-limits',span('',zero?'0% · '+t('off'):'1%'),span('','50%')));
    const avatarRow=imageControl('avatar'),wallpaperRow=imageControl('wallpaper');
    const native=ui.mac?div('style-section style-native',previewPane,para(t('macPicture'))):div('style-section style-native',previewPane,
        labeled('overlay',toggleOverlay),opacity,contrastHint,
        !windows&&para(t('windowsOnly'),'warn-text'));
    const pictures=div('style-section style-pictures',el('h2','',t('wallpaper')),selector,
        wallpaperRow,progress,errors,para(t('photoHelp')),
        div('color-line',title('accent',color),hex,chooseAccent),
        codex&&!ui.mac&&labeled('matchTheme',match),codex&&!ui.mac&&para(t('matchHint')));
    const personal=div('style-section style-personal',avatarRow,
        div('name-pair',title('label',name),title('folder',folder)),suggestions,
        !ui.desktop&&codex&&labeled('slot',number),!ui.desktop&&para(t(codex?'shortcutHint':'codexOnly')));
    if(codex)p.append(native);else p.classList.add('profile-only');
    // The avatar file field precedes wallpaper for keyboard and form compatibility.
    p.append(personal,pictures);
    if(codex){
        if(!ui.mac)native.append(para(t('overlayHint')));
        if(preview)native.append(para(t('fake'),'demo-note'));
    }
    renderImage();
    async function submit(){
        if(work||!p.isConnected||settings.privacy)return;
        const style={label:name.value.trim(),folder:folder.value.trim(),accent:validAccent(color.value),
            ...(loaded.preset?{preset:loaded.preset}:{}),
            slot:ui.desktop?draft.slot:codex?Number(number.value):0,overlay:codex&&!!draft.overlay,
            intensity:zero?draft.intensity:Number(int.value),matchTheme:codex&&!!draft.matchTheme};
        await send('style',{id:account.id,style,...edits},'detail');
    }
    // Wait until the pane is actually in the document, and never replace a user's
    // new upload with a pending read of the previous picture.
    queueMicrotask(()=>{
        if(!p.isConnected)return;
        for(const kind of ['avatar','wallpaper'])operation(async()=>{
            const current=await library.read(account,kind);
            if(!(kind in edits)&&p.isConnected){
                loaded[kind]=current;
                if(kind==='wallpaper')loaded.preset=current&&Object.hasOwn(scenes,account.style?.preset)?
                    account.style.preset:Object.keys(scenes).find(k=>scenes[k].src===current);
            }
        });
    });
    return [header,p,el('footer','',cancel,save)];
}
