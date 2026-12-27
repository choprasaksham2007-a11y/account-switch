"""Release UI checks for Codex and Antigravity Account Switcher.

Local fixture only. No browser profile, native messaging host or provider is used.
Usage: python tests/ui_next_qa.py [--screenshots PATH] [--demo FILE]
"""
import argparse
import functools
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from threading import Thread
from playwright.sync_api import sync_playwright

ROOT=Path(__file__).resolve().parents[1]/'extension'
class Silent(SimpleHTTPRequestHandler):
    def log_message(self,*args):
        pass
    def end_headers(self):
        self.send_header('Content-Security-Policy',"script-src 'self'; object-src 'none'; base-uri 'none'; frame-ancestors 'none'; connect-src 'none'")
        super().end_headers()

def tests(pw,args,url):
    errors=[]
    browser=pw.chromium.launch()
    page=browser.new_page(viewport={'width':1280,'height':900},device_scale_factor=1,
        color_scheme='light',reduced_motion='reduce',locale='en-US')
    page.set_default_timeout(4000)
    page.on('pageerror',lambda e:errors.append(str(e)))
    page.on('console',lambda m:errors.append(m.text) if m.type=='error' and 'favicon' not in m.text else None)
    page.add_init_script("""window.calls=[];window.chrome={...window.chrome,runtime:{
        sendMessage:async m=>{window.calls.push(m.op);return {ok:false,disconnected:true,error:'Fixture offline'}},
        onMessage:{addListener(fn){window.workerBroadcast=fn;}},getManifest:()=>({version:'0.2.0'}),id:'fixture'
    }};""")
    def button(name):
        return page.get_by_role('button',name=name,exact=True).first
    def click(name):
        button(name).click()
    def shot(name):
        if not args.screenshots:return
        page.evaluate("async()=>{await document.fonts.ready;await Promise.all([...document.images].filter(i=>i.src).map(i=>i.decode().catch(()=>{})))}")
        page.screenshot(path=args.screenshots/(name+'.png'))
    def fit(anything=''):
        clipped=page.evaluate("""()=>[...document.querySelectorAll('html,body,main,.pane,header,footer,section,.dashboard,.stat-block,.hero,.smart-account,.preference,.style-section,.scene-list,.profile-top,.dialog-body,.accounts-column,.search-bar,dialog[open]')].filter(x=>x.clientWidth&&x.scrollWidth>x.clientWidth+2).map(x=>[x.className||x.tagName,x.clientWidth,x.scrollWidth])""")
        assert not clipped,(anything,clipped)
        assert not errors,errors
    def resize(w,h):
        page.set_viewport_size({'width':w,'height':h})
        page.evaluate('()=>new Promise(done=>requestAnimationFrame(()=>requestAnimationFrame(done)))')
    def current(name):
        page.locator('#app[data-page="'+name+'"]').first.wait_for()
    def control(key):
        return page.locator('[name="'+key+'"]')
    def demo():
        page.goto(args.demo.as_uri() if args.demo else url+'?demo=1&view=dashboard')
        page.locator('.dashboard').first.wait_for()
    demo()
    page.locator('.hero .painted-wallpaper').wait_for()
    shot('Dashboard')
    fit('desktop')
    click('Usage')
    page.locator('.insights-page').wait_for()
    fit('history')
    shot('Usage')
    assert page.locator('.graph-key').count()>1
    for key in ('month','week','day'):
        control('historyRange').select_option(key)
        assert page.locator('.graph-key').count()>1
    control('historyAccount').select_option(index=2)
    click('7 days')
    assert page.locator('.graph-key').count()>1
    click('Next month')
    click('Previous month')
    if not page.locator('.day-cell:has(.day-dot)').count():click('Next month')
    page.locator('.day-cell:has(.day-dot)').first.click()
    assert page.locator('.day-cell[aria-pressed=true]:focus').count()==1
    page.locator('.graph-key').first.focus()
    page.keyboard.press('ArrowRight')
    assert page.locator('.graph-key').nth(1).evaluate('x=>x===document.activeElement')
    assert page.locator('.plot-tip').first.is_visible()
    click('Back')
    click('Smart Switch')
    current('smart')
    assert 'Personal' in page.locator('.smart-account').first.inner_text()
    shot('Rank')
    page.locator('.smart-account .quick').first.click()
    click('Cancel')
    click('Back')
    first_wall=page.locator('.hero .painted-wallpaper').get_attribute('src')
    click('Switch back')
    click('Switch account')
    assert 'Personal' in page.locator('.hero .name').inner_text()
    assert page.locator('.hero .painted-wallpaper').get_attribute('src')!=first_wall
    click('Switch back')
    click('Switch account')
    click('Personalize')
    current('personalize')
    fit('editor')
    shot('Personalize')
    for size in ((320,600),(398,510),(808,860),(1240,880)):
        resize(*size);fit(('personalize',size))
    control('label').fill('Night shift')
    control('folder').fill('Creative')
    control('slot').select_option('2')
    control('avatar').set_input_files(str(ROOT/'assets'/'dune.jpg'))
    page.locator('.photo-avatar img').wait_for()
    assert page.locator('.photo-avatar img').evaluate('i=>i.naturalWidth===192')
    control('wallpaper').set_input_files(dict(name='bad.jpg',mimeType='image/jpeg',buffer=b'<svg/>'))
    page.locator('.image-errors:not(:empty)').wait_for()
    assert not page.locator('footer .primary').is_disabled()
    page.locator('.photo-row').nth(1).locator('button.link').click()
    assert control('overlay').is_disabled() and not control('overlay').is_checked()
    control('wallpaper').set_input_files(str(ROOT/'assets'/'tide.jpg'))
    page.wait_for_function("()=>document.querySelector('.style-photo').src.startsWith('data:image/jpeg;base64,')")
    page.wait_for_function("()=>!document.querySelector('footer .primary').disabled")
    assert page.locator('.style-photo').evaluate('i=>i.src.length<600000&&i.naturalWidth<=1600&&i.naturalHeight<=1000')
    control('overlay').click()
    click('Match image')
    page.locator('[name=intensity]').fill('12')
    assert page.locator('.wall-preview .style-photo').evaluate("e=>getComputedStyle(e).opacity")=='0.12'
    assert control('intensity').get_attribute('max')=='50'
    control('intensity').fill('50')
    assert page.locator('.contrast-hint').is_visible()
    assert page.locator('.wall-preview .style-photo').evaluate("e=>getComputedStyle(e).opacity")=='0.5'
    assert page.locator('.scene').count()==5
    previews=set()
    for choice in ['Grove','Aurora','Summit','Tide','Dune']:
        click(choice)
        page.locator('.scene[aria-pressed=true][data-preset="'+choice.lower()+'"]').wait_for()
        previews.add(page.locator('.style-photo').evaluate('i=>i.src'))
    assert len(previews)==5
    assert control('accent').input_value().lower()=='#b73c2a'
    click('Save')
    current('detail')
    assert 'Night shift' in page.locator('.detail-head').inner_text()
    click('Back')
    assert page.locator('.hero .avatar img').count()==1
    control('groupFilter').select_option(label='Creative')
    assert page.locator('.profile').count()==1
    control('groupFilter').select_option(index=0)
    click('Hide personal details')
    assert '@' not in page.locator('#app').inner_text()
    assert 'Night shift' not in page.locator('#app').inner_text()
    assert not page.locator('.profile .painted-wallpaper,.profile .avatar img,select[name=groupFilter]').count()
    click('Show personal details')
    click('Settings')
    control('layout').select_option('dashboard')
    control('glass').fill('40');control('blur').fill('12')
    click('Back')
    resize(320,600);fit('frost')
    assert page.locator('.side-summary').count()==1
    assert page.locator('.hero .bars').evaluate("n=>getComputedStyle(n).backdropFilter.includes('12px')")
    resize(1240,880)
    click('Settings')
    control('quick').click()
    click('Cancel')
    assert not control('quick').is_checked()
    control('autoSwitch').click()
    click('Enable')
    assert control('autoSwitch').is_checked()
    control('monitor').click()
    assert not control('autoSwitch').is_checked() and not control('autoSwitch').is_enabled()
    control('quick').click()
    click('Enable')
    click('Back')
    click('Switch back')
    assert not page.locator('dialog[open]').count()
    assert 'Personal' in page.locator('.hero .name').inner_text()
    assert not page.evaluate('calls.length')
    print('PASS dashboard, trend filters, reset calendar, ranking, switch, wallpapers, upload, folder, privacy and risk opt-ins')
    demo()
    for lang in ['en','it','zh-CN','es','hi']:
        page.locator('header .icon-settings').click()
        control('language').select_option(lang)
        for size in [(320,560),(398,510),(801,860),(1140,750)]:
            resize(*size);fit((lang,'settings',size))
        page.locator('.icon-back').first.click()
        for size in [(320,560),(398,510),(825,795),(1110,740)]:
            resize(*size);fit((lang,'accounts',size))
            if lang=='en' and size[0]==320:shot('Narrow')
            if lang=='en' and size[0]==398:shot('Popup')
        page.locator('.workspace-nav .icon-chart').click()
        for size in [(320,560),(398,510),(825,795),(1110,740)]:
            resize(*size);fit((lang,'usage',size))
        page.locator('.icon-back').first.click()
    assert not page.evaluate('calls.length')
    resize(1280,900)
    page.emulate_media(color_scheme='dark')
    demo()
    shot('Dark')
    fit()
    page.emulate_media(color_scheme='light')
    print('PASS five locales across 320/398px panels and tablet/desktop, dark palette, no extension calls in preview')
    if args.demo:
        browser.close();return
    resize(370,834)
    page.goto(url+'?demo=1&view=side')
    page.locator('.dashboard').wait_for()
    shot('Side')
    fit('side')
    assert page.evaluate('document.body.offsetHeight')==834
    click('Settings')
    click('Security & backups')
    assert button('Encrypt saved logins').is_disabled()
    click('Back')
    click('Connection check')
    assert 'Demo only' in page.locator('main').inner_text()
    assert not page.evaluate('calls.length')
    page.goto(url)
    page.locator('.welcome').wait_for()
    page.evaluate("""async()=>{
        const {demoState}=await import('./demo.js');
        const model=demoState({theme:'light',language:'en',monitor:true,low:0,rows:5});
        model.platform='windows';model.accounts.forEach(a=>{a.style.hasWallpaper=false;delete a.pictures});
        model.accounts[0].email='hidden@example.org';
        model.security={pin:false,encrypted:false,idleMinutes:15,hello:false,locked:false};
        model.hosted=true;
        window.model=model;window.probe=[];
        chrome.permissions={request:async()=>false};
        chrome.runtime.sendMessage=async m=>{
            calls.push(m.op);
            probe.push([m.op,m.action||'',!!m.confirmed]);
            if(m.op==='style')return {ok:false,error:'Test style rejected'};
            if(m.op==='history')return {ok:true,state:{history:model.history}};
            if(m.op==='asset')return {ok:true,state:{asset:null}};
            if(m.op==='settings')model.settings=m.settings;
            if(m.op==='security'){
                if(m.action==='encrypt')model.security.encrypted=true;
                if(m.action==='enablepin')model.security.pin=true;
                if(m.action==='hello')model.security.hello=m.enabled;
                if(m.action==='idle')model.security.idleMinutes=m.minutes;
                if(m.action==='lock')model.locked=model.security.locked=true;
                if(m.action==='unlock'){
                    if(m.pin.length!==6)return {ok:false,error:'Invalid'};
                    model.locked=model.security.locked=false;
                }
            }
            if(m.op==='project')model.accounts.find(a=>a.id===m.id).projectSet=m.action==='choose';
            if(m.op==='diagnostics')model.diagnostics={version:'0.2.0',origin:true,registered:true,cli:true,desktop:true,backup:false,data:true,extra:'do not log'};
            if(model.locked)return {ok:true,state:{platform:'windows',version:'0.2.0',security:model.security,locked:true}};
            return {ok:true,state:structuredClone(model)};
        };
    }""")
    click('Check connection')
    page.locator('.profile-title').first.click()
    click('Personalize')
    control('label').fill('Unsaved')
    click('Save')
    page.locator('[role=alert]').filter(has_text='Test style rejected').wait_for()
    click('Close')
    assert control('label').input_value()=='Unsaved'
    click('Cancel')
    click('Choose startup folder')
    page.get_by_text('Folder selected').wait_for()
    click('Clear folder')
    click('Launch Codex')
    click('Back')
    resize(1280,900);fit('native dashboard');shot('Windows')
    resize(370,834)
    click('Settings')
    control('autoUpdate').click()
    assert not control('autoUpdate').is_checked()
    click('Security & backups')
    assert not button('Set a PIN').is_enabled()
    click('Encrypt saved logins')
    page.locator('dialog .primary').click()
    click('Set a PIN')
    fields=page.locator('dialog input')
    fields.first.fill('123456')
    fields.nth(1).fill('654321')
    page.locator('dialog .primary').click()
    assert page.locator('dialog .input-error').is_visible()
    fields.nth(1).fill('123456')
    page.locator('dialog .primary').click()
    control('idleMinutes').select_option('5')
    control('hello').click()
    click('Enable')
    assert control('hello').is_checked()
    click('Create backup')
    fields.first.fill('a fictional test phrase')
    fields.nth(1).fill('a fictional test phrase')
    page.locator('dialog .primary').click()
    click('Erase local profiles')
    fields.first.fill('123456');fields.nth(1).fill('NOTHING')
    page.locator('dialog .danger').click()
    assert 'wipe' not in page.evaluate('calls')
    click('Cancel')
    click('Lock profiles')
    current('locked')
    assert 'hidden@example.org' not in page.content()
    page.locator('.unlock-form input').fill('123456')
    click('Unlock')
    current('home')
    click('Settings')
    click('Connection check')
    assert 'do not log' not in page.content()
    with page.expect_download() as event:
        click('Download local report')
    payload=event.value.path().read_text('utf-8')
    assert 'extra' not in payload and 'hidden@example.org' not in payload and '0.2.0' in payload
    click('Repair connection')
    page.locator('dialog .primary').click()
    click('Back')
    page.evaluate("()=>{window.model.locked=true;window.workerBroadcast({event:'locked'},{id:'fixture'})}")
    current('locked')
    assert '@example.org' not in page.content()
    checks=page.evaluate("probe.map(p=>p.slice(0,2).join(':'))")
    assert all(op in checks for op in ('project:choose','project:clear','launch:','backup:export','repair:','security:lock','security:unlock','security:enablepin'))
    assert not errors,errors
    print('PASS Windows fixture folder, launch, download permission, encryption, PIN, idle, Hello, backup, wipe guard, lock broadcast, report minimization and repair')
    uid='040c9d2a-e7d7-41ea-9a29-baea0d9fb92b'
    page.add_init_script("""(()=>{
        const account=(id,name,active)=>({id,name,active,updatedAt:new Date().toISOString(),provider:'codex',
          style:{slot:active?0:1},usage:{five:90,weekly:80}});
        const profiles=[account('test','Active',true),account('040c9d2a-e7d7-41ea-9a29-baea0d9fb92b','Other',false)];
        const mode={version:'0.2.0',settings:{quick:true,language:'en'},platform:'windows',accounts:profiles};
        window.fragmentCalls=[];
        const worker=async msg=>{
            window.fragmentCalls.push([msg.op,location.hash,location.search,msg.page,msg.id]);
            if(msg.op==='history')return {ok:true,state:{history:{samples:[],switches:[]}}};
            if(msg.op==='dashboard')return {ok:true};
            return {ok:true,state:mode};
        };
        document.addEventListener('readystatechange',()=>{
            if(document.readyState==='interactive')chrome.runtime.sendMessage=worker;
        });
    })()""")
    page.goto(url+'?view=dashboard&slot=1')
    page.locator('dialog[open]').wait_for()
    assert not page.evaluate("fragmentCalls.some(([op,hash,params])=>op==='switch'||hash||params.includes('slot'))")
    click('Cancel')
    for view in ['personalize','detail']:
        # A dashboard link opens a fresh tab. Navigating between fragments
        # within the same document would deliberately keep the current view.
        page.goto('about:blank')
        page.goto(url+'?view=dashboard#'+view+'/'+uid)
        current(view)
        assert not page.evaluate("fragmentCalls.some(([op,hash])=>hash)")
    page.goto(url)
    page.locator('.profile-title').nth(1).click()
    click('Open dashboard')
    assert page.evaluate("fragmentCalls.at(-1).slice(-2)")==['detail',uid]
    click('Personalize')
    control('label').fill('Pending')
    click('Open dashboard')
    page.locator('dialog[open]').wait_for()
    page.locator('dialog .primary').click()
    assert page.evaluate("fragmentCalls.at(-1).slice(-2)")==['personalize',uid]
    assert not errors,errors
    print('PASS quick setting still confirms URL slots, dashboard routes remove identifiers before requests and guard drafts')
    browser.close()

if __name__=='__main__':
    p=argparse.ArgumentParser()
    p.add_argument('--screenshots',type=Path)
    p.add_argument('--demo',type=lambda v:Path(v).resolve())
    args=p.parse_args()
    if args.screenshots:args.screenshots.mkdir(parents=True,exist_ok=True)
    http=ThreadingHTTPServer(('127.0.0.1',0),functools.partial(Silent,directory=str(ROOT)))
    Thread(target=http.serve_forever,daemon=True).start()
    try:
        with sync_playwright() as pw:tests(pw,args,f'http://127.0.0.1:{http.server_port}/popup.html')
    finally:
        http.shutdown()
        http.server_close()
