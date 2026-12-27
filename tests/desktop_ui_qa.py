from pathlib import Path
import sys

from ui_next_qa import ROOT,Silent
from playwright.sync_api import sync_playwright
from http.server import ThreadingHTTPServer
from threading import Thread
from functools import partial
directory=Path(__file__).resolve().parents[1]/'build'/'windows-ui'
directory.mkdir(parents=True,exist_ok=True)
with ThreadingHTTPServer(('127.0.0.1',0),partial(Silent,directory=str(ROOT))) as server:
    Thread(target=server.serve_forever,daemon=True).start()
    url=f'http://127.0.0.1:{server.server_port}/popup.html?view=dashboard'
    with sync_playwright() as pw:
        errors=[]
        browser=pw.chromium.launch()
        page=browser.new_page(viewport={'width':1280,'height':840},locale='en-US',color_scheme='light',reduced_motion='reduce')
        page.set_default_timeout(6000)
        page.on('pageerror',lambda e:errors.append(str(e)))
        page.on('console',lambda m:errors.append(m.text) if m.type=='error' and 'favicon' not in m.text else None)
        page.add_init_script("""window.calls=[];window.closedDemo=false;
        window.accountSwitchDesktop={
            id:'account-switch-desktop',getManifest:()=>({version:'0.3.0'}),onMessage:{addListener(fn){window.evt=fn;}},
            closeDemo(){window.closedDemo=true},sendMessage:async m=>{
                calls.push(m);
                if(location.search.includes('broken'))return {ok:false,disconnected:true,error:'Fixture offline'};
                if(m.op==='history')return {ok:true,state:{history:model.history}};
                if(m.op==='asset')return {ok:true,state:{asset:null}};
                if(m.op==='settings')model.settings=m.settings;
                if(m.op==='style')Object.assign(model.accounts.find(a=>a.id===m.id),{style:m.style});
                if(m.op==='diagnostics')model.diagnostics={version:'0.3.0',registered:true,origin:true,cli:true,desktop:true,protected:true,data:true,companion:true,backup:false,hosted:false,noise:'must not appear'};
                if(model.locked)return {ok:true,state:{platform:'windows',version:'0.3.0',security:model.security,locked:true}};
                return {ok:true,state:structuredClone(model)}
            }};
        window.model={version:'0.3.0',platform:'windows',settings:{monitor:false,language:'en',low:30,rows:5},accounts:[],security:{pin:false,encrypted:true,hello:false,locked:false,idleMinutes:15},history:{samples:[],switches:[]},log:[]};
        """)
        def fit(x):
            page.evaluate("async()=>{await document.fonts.ready;await Promise.all([...document.images].filter(i=>i.src).map(i=>i.decode().catch(()=>{}))) }")
            issues=page.evaluate("""()=>[...document.querySelectorAll("html,body,main,.workspace,.start-card,.start-body,.pane,header,footer,.profile,.gauge,.nav-item,.settings,.preference,dialog[open]")].filter(el=>el.clientWidth&&el.scrollWidth>el.clientWidth+2).map(el=>[el.tagName,el.className,el.scrollWidth,el.clientWidth])""")
            assert not issues,(x,issues)
            assert not errors,errors
        def shot(x):
            fit(x)
            page.screenshot(path=str(directory/(x+'.png')),animations='disabled')
        def resize(w,h):
            page.set_viewport_size(dict(width=w,height=h))
            page.locator('html[data-view="'+('desk' if w>=780 else 'tab')+'"]').wait_for()
            page.evaluate('()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)))')
        def click(name):page.get_by_role('button',name=name,exact=True).first.click()
        def text():return page.locator('main').inner_text()
        def loc(q):return page.locator(q)
        def home():loc('.hero').wait_for()
        def view(k):loc(f'main[data-page="{k}"]').wait_for()
        def nativeOnly():
            for s in ('chrome','extension','connector','notification','shortcut key','ctrl+shift'):
                assert s not in text().lower(),(s,text()[:1200])
        page.goto(url)
        loc('.desktop-start').wait_for()
        print(text()[:320])
        shot('windows-first-run')
        resize(480,680);shot('windows-first-narrow');resize(1280,840)
        loc('.start-body .secondary').click()
        home();shot('windows-dashboard')
        resize(480,680);shot('windows-narrow')
        resize(900,680);shot('windows-900')
        resize(1120,780);shot('windows-mid')
        resize(1280,840);page.emulate_media(color_scheme='dark');shot('windows-dark')
        page.emulate_media(color_scheme='light')
        print('PASS first run and dashboard')
        click('Switch back')
        assert loc('dialog[open] input[type=checkbox]').count()==1
        assert not loc('dialog input[type=checkbox]').is_checked()
        click('Switch account')
        assert 'Personal' in loc('.hero .name').inner_text()
        assert page.evaluate('calls.map(m=>m.op)')==['status']
        loc('.demo-badge').click()
        loc('.desktop-start').wait_for()
        assert page.evaluate('calls.map(m=>m.op)')==['status','status']
        page.goto(url+'&demo=1')
        home()
        loc('.demo-badge').click()
        assert page.evaluate('closedDemo && calls.length===0')
        print('PASS demo isolation, switch consent and exit')
        page.goto(url+'&slot=1')
        loc('.desktop-start').wait_for()
        page.evaluate("""async()=>{const {demoState}=await import('./demo.js');model.accounts=demoState({}).accounts.map(a=>({...a,style:{...a.style,hasWallpaper:false,overlay:false,slot:a.active?2:0}}));model.accounts.forEach(a=>delete a.pictures);evt({event:'refreshed'},{id:accountSwitchDesktop.id})}""")
        home();nativeOnly()
        click('Personalize');view('personalize')
        assert not loc('[name=slot]').count()
        loc('[name=label]').fill('Fixture')
        click('Save');view('detail')
        assert page.evaluate("calls.find(m=>m.op==='style').style.slot") == 2
        print('PASS desktop refresh, personalization preserves slot')
        click('Settings');view('settings')
        assert all(loc('[name='+n+']').count()==0 for n in ['autoUpdate','low','updates','badge','window'])
        assert loc('.check-results').count()==0
        loc('[name=monitor]').click();assert page.evaluate('model.settings.monitor')
        loc('[name=monitor]').click();assert not page.evaluate('model.settings.monitor')
        nativeOnly()
        click('System check');view('diagnostics');nativeOnly()
        assert loc('.check-results').is_hidden()
        click('Select report text')
        assert loc('.check-results').evaluate("x=>x.selectionStart===0&&x.selectionEnd===x.value.length&&x.value.length>20&&!x.value.includes('must not appear')")
        shot('windows-check')
        print('PASS safe system report')
        page.evaluate("()=>{model.locked=model.security.locked=true;model.security.pin=true;evt({event:'locked'},{id:accountSwitchDesktop.id})}")
        view('locked')
        assert '@example' not in text()
        assert not errors,errors
        print('PASS lock')
        page.goto(url+'&broken')
        loc('.desktop-start').wait_for();nativeOnly();shot('windows-retry')
        loc('.start-body .secondary').click()
        home()
        loc('.demo-badge').click()
        loc('.desktop-start').wait_for()
        page.goto(url);loc('.desktop-start').wait_for()
        click('Move your accounts');view('guide');nativeOnly()
        click('Add account');view('add');nativeOnly()
        loc('.add-choice').first.click()
        assert 'Background refresh is on.' not in loc('dialog[open]').inner_text()
        click('Cancel');click('Back')
        for lang in ['it','es','hi','zh-CN','en']:
            loc('.start-links button').first.click();view('settings')
            loc('[name=language]').select_option(lang)
            page.locator('html[lang="'+lang+'"]').wait_for()
            for size in [(1280,840),(826,710),(480,680),(320,548)]:
                resize(*size);fit((lang,'settings',size))
            page.keyboard.press('Escape')
            loc('.desktop-start').wait_for()
            for size in [(320,548),(480,680),(780,640),(900,680),(1120,780)]:
                resize(*size);fit((lang,'start',size))
                if lang=='hi' and size[0]==780:shot('windows-first-hindi')
            loc('.start-body .secondary').click()
            home()
            assert page.locator('html').get_attribute('lang')==lang
            for size in [(320,548),(480,680),(780,640),(900,680),(1120,780)]:
                resize(*size);fit((lang,'dashboard',size))
            loc('header .icon-settings').first.click()
            loc('[name=layout]').select_option('compact')
            page.keyboard.press('Escape');home()
            for size in [(320,548),(480,680),(780,640),(900,680),(1120,780)]:
                resize(*size);fit((lang,'compact',size))
            loc('.demo-badge').click()
            loc('.desktop-start').wait_for()
        print('PASS desktop offline, guide, consent, locales, settings, compact')
        browser.close()
    server.shutdown()
