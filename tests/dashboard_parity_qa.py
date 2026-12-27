"""Exercise current dashboard controls and privacy with fictional browser fixtures.

Run python -B tests/dashboard_parity_qa.py [--screenshots DIR].
No browser account, native messaging, actual desktop app or network service is used.
"""
import argparse
import json
from functools import partial
from http.server import ThreadingHTTPServer
import base64
from pathlib import Path
from threading import Thread

from playwright.sync_api import expect, sync_playwright
from ui_next_qa import ROOT, Silent


# This adapter returns only the public metadata the native host supplies. Use
# the real UI, the demo's fictional identities, and the bundled scene artwork.
ART = "data:image/jpeg;base64," + base64.b64encode((ROOT/"assets"/"summit.jpg").read_bytes()).decode("ascii")

class FixtureServer(ThreadingHTTPServer):
    request_queue_size=64

FIXTURE = r"""
const {native,mac,language,version}=CONFIG;
Object.defineProperty(navigator,'platform',{value:mac?'MacIntel':'Win32'});
Object.defineProperty(navigator,'userAgentData',{value:{platform:mac?'macOS':'Windows'}});
window.messages=[];
let readiness;
async function initialize(){
    const {demoState}=await import('./demo.js');
    const date=minutes=>new Date(Date.now()+minutes*60000).toISOString();
    const state=demoState({language,monitor:true,tray:false,rows:5},native);
    state.settings.highlightPointer=false;
    state.platform=mac?'macos':'windows';
    state.capabilities.fastRefresh=true;
    state.capabilities.waitRefresh=true;
    state.security.encrypted=true;
    const [first,second,third]=state.accounts;
    window.bill={checkedAt:date(-1),active:true,plan:'Team',willRenew:true,
        delinquent:false,validUntil:date(40*24*60)};
    first.subscription=bill;
    second.subscription={...bill,plan:'Plus',willRenew:false,delinquent:true,checkedAt:date(-60)};
    second.subscriptionError='rateLimited';
    third.subscription={...bill,plan:'Free',validUntil:null,willRenew:null,delinquent:null};
    third.usage.credits='0.00';
    third.usage.resets=0;
    for(const a of state.accounts)delete a.pictures;
    // The real host returns a stored JPEG. Avoid a second HTTP request and
    // a render-to-canvas round trip before every fixture status reply.
    window.art=STORED_JPEG;
    window.model=state;
}
const api={id:'fixture',getManifest:()=>({version}),onMessage:{addListener(fn){window.eventFromHost=fn;}},
    sendMessage:async msg=>{
        messages.push(msg);
        if(location.search.includes('offline'))return {ok:false,error:'Offline',disconnected:true};
        readiness??=initialize();
        await readiness;
        if(window.fail===msg.op)return {ok:false,error:window.diagnostic};
        const profile=model.accounts.find(a=>a.id===msg.id);
        switch(msg.op){
            case 'startrefresh':
                model.refreshing={done:0,total:msg.id?1:model.accounts.length,elapsedMs:0};
                window.pollNumber=0;
                window.only=msg.id;
                break;
            case 'waitrefresh':
                if (msg.op==='waitrefresh') await new Promise(resolve=>setTimeout(resolve,35));
                // A finished refresh also returns the latest status.
            case 'status':
                if(model.refreshing){
                    window.pollNumber++;
                    if(window.pollNumber===1){
                        const selected=window.only?model.accounts.find(a=>a.id===window.only):model.accounts[0];
                        selected.usage.five=19;
                        model.refreshing.done=1;
                        model.refreshing.elapsedMs=122;
                    }else if(window.finishRefresh){
                        model.accounts[1].usage.weekly=41;
                        model.refreshStats={elapsedMs:888,finished:model.refreshing.total};
                        delete model.refreshing;
                    }
                }
                break;
            case 'history':return {ok:true,state:{history:model.history}};
            case 'asset':return {ok:true,state:{asset:art}};
            case 'settings':model.settings=msg.settings;break;
            case 'subscription':
                if(msg.confirmed!==true||!model.settings.liveBilling)throw Error('Missing consent');
                profile.subscription={...profile.subscription,checkedAt:new Date().toISOString()};
                delete profile.subscriptionError;
                break;
            case 'style':profile.style={...profile.style,...msg.style};break;
            case 'move':{
                const index=model.accounts.findIndex(a=>a.id===msg.to);
                if(index<0||profile.provider!==model.accounts[index].provider)throw Error('Invalid reorder');
                model.accounts.splice(model.accounts.indexOf(profile),1);
                model.accounts.splice(index,0,profile);
                break;
            }
            case 'startup':model.startup=msg.enabled;break;
            case 'checkrelease':model.release={version:'0.5.0',newer:true,checkedAt:new Date().toISOString()};break;
        }
        return {ok:true,state:structuredClone(model)};
    }};
if(native)window.accountSwitchDesktop=api;
else window.chrome={...window.chrome,runtime:api};
"""


class Fixture:
    def __init__(self, browser, origin, *, native=True, mac=False, language='en',
                 width=1280, height=900, dark=False, surface='popup.html?view=dashboard'):
        self.page=browser.new_page(viewport=dict(width=width, height=height), locale='en-GB',
                                   color_scheme='dark' if dark else 'light', reduced_motion='reduce')
        self.errors=[]
        self.page.on('pageerror',lambda e:self.errors.append(str(e)))
        self.page.set_default_timeout(5000)
        config=dict(native=native,mac=mac,language=language,
                    version=json.loads((ROOT/'manifest.json').read_text('utf-8'))['version'])
        self.page.add_init_script(FIXTURE.replace("CONFIG",json.dumps(config)).replace("STORED_JPEG",json.dumps(ART)))
        self.origin=origin
        self.page.goto(origin+surface)
        try:
            wallpaper=self.loc('.hero .painted-wallpaper')
            wallpaper.wait_for(timeout=15000)
            assert wallpaper.evaluate("async i=>{await i.decode();return i.naturalWidth>0;}")
        except Exception:
            print('Wallpaper failed',surface,width,language,self.errors,
                  self.page.evaluate("window.messages?.map(m=>m.op)"))
            raise
        self.fit()

    def loc(self,s):
        return self.page.locator(s)

    def control(self,k):
        return self.loc(f'[name="{k}"]')

    def click(self,name):
        self.page.get_by_role('button',name=name,exact=True).first.click()

    def fit(self):
        self.page.evaluate("""async()=>{
            await document.fonts.ready;
            await Promise.all([...document.images].filter(i=>i.src).map(i=>i.decode().catch(()=>{})));
        }""")
        issues=self.page.evaluate("""()=>[...document.querySelectorAll('html,body,main,.workspace,.profile,.signal-line,.billing-panel,.line,.pane,header,footer,.quota-groups,.gauge,.nav-item,.settings,.preference,.opacity-field,dialog[open]')]
          .filter(n=>n.clientWidth&&n.scrollWidth>n.clientWidth+2).map(n=>[n.className||n.tagName,n.clientWidth,n.scrollWidth])""")
        assert not issues,issues
        assert not self.errors,self.errors

    def shot(self,path,name):
        self.fit()
        if path:
            self.page.screenshot(path=path/(name+'.png'),animations='disabled')

    def consent(self,name):
        self.control(name).click()
        self.loc('dialog[open] .primary').click()
        expect(self.control(name)).to_be_checked()

    def close(self):
        assert not self.errors,self.errors
        self.page.close()


def desktop_checks(browser,origin,path):
    s=Fixture(browser,origin)
    page=s.page
    labels=page.evaluate("""async()=>{
        const {health,rankAccounts}=await import('./insights.js');
        const now=Date.now(),iso=offset=>new Date(now+60000*offset).toISOString();
        const a={...model.accounts[1],subscriptionError:null,validUntil:iso(-80),subscription:bill};
        const aged={...a,subscription:{...bill,checkedAt:iso(-20)}};
        const inactive={...a,validUntil:iso(60),subscription:{...aged.subscription,active:false},subscriptionError:'forbidden'};
        const free={...a,subscription:{...bill,plan:'free',validUntil:null}};
        const mismatch={...a,subscriptionError:'mismatch'};
        return [health(a),health(aged),health(inactive),health(free),health(mismatch),
            rankAccounts([inactive,mismatch]).length];
    }""")
    assert labels==['ready','expired','billingInactive','ready','error',0],labels
    assert s.loc('.profile .signal-line').count()==3
    expect(s.loc('.profile .reset-bank').last).to_have_text('Resets left 0')
    expect(s.loc('.profile .balance').last).to_have_text('Credits 0.00')
    expect(s.loc('.profile .group-name')).to_have_text(['Gemini','Claude'])
    assert s.loc('.billing-source').count()==0
    s.loc('.hero .profile-title').click()
    expect(s.loc('.snapshot-label')).to_have_text('At sign-in')
    assert s.loc('.request-billing').count()==0
    s.click('Settings')
    s.control('liveBilling').click()
    expect(s.loc('dialog')).to_contain_text('chatgpt.com')
    s.click('Cancel')
    assert not page.evaluate("messages.some(m=>m.op==='subscription'||m.op==='settings')")
    s.control('keepReaders').click()
    expect(s.loc('dialog')).to_contain_text('chatgpt.com')
    expect(s.loc('dialog')).to_contain_text('60 seconds')
    s.click('Cancel')
    assert not page.evaluate("messages.some(m=>m.op==='settings')")
    s.consent('keepReaders')
    assert page.evaluate('model.settings.keepReaders===true && model.settings.directUsage===true')
    s.control('keepReaders').click()
    assert page.evaluate('model.settings.keepReaders===false && model.settings.directUsage===false')
    # A 0.4.1 store remembers local reader reuse only. Upgrading must be
    # explicit and cancel must leave that preference intact.
    # Status notifications refresh the account list, never a settings draft.
    s.click('Accounts')
    page.evaluate("""()=>{
        model.settings.keepReaders=true;
        eventFromHost({event:'refreshed'},{id:accountSwitchDesktop.id});
    }""")
    s.click('Settings')
    expect(s.control('keepReaders')).to_be_checked()
    upgrade=page.get_by_role('button',name='Speed up the first refresh',exact=True)
    expect(upgrade).to_be_visible()
    upgrade.click()
    expect(s.loc('dialog')).to_contain_text('chatgpt.com')
    s.click('Cancel')
    assert page.evaluate('model.settings.keepReaders && !model.settings.directUsage')
    upgrade.click()
    s.loc('dialog[open] .primary').click()
    expect(upgrade).to_have_count(0)
    assert page.evaluate('model.settings.keepReaders && model.settings.directUsage')
    s.control('keepReaders').click()
    s.consent('liveBilling')
    expect(s.control('keepReaders')).to_be_disabled()
    s.control('highlightPointer').click()
    assert page.evaluate('model.settings.highlightPointer===true')
    for name in ('low','window','badge','hideOnClose'):
        expect(s.control(name)).to_be_disabled()
    s.control('tray').click()
    for name in ('low','window','badge','hideOnClose'):
        expect(s.control(name)).to_be_enabled()
    s.control('hideOnClose').click()
    s.control('window').select_option('weekly')
    s.control('low').select_option('17')
    assert page.evaluate("model.settings.window==='weekly'&&model.settings.low===17&&model.settings.hideOnClose")
    s.control('monitor').click()
    expect(s.control('low')).to_be_disabled()
    s.control('monitor').click()
    s.control('startup').click()
    s.click('Cancel')
    assert not page.evaluate("messages.some(m=>m.op==='startup')")
    s.consent('startup')
    assert page.evaluate("messages.at(-1)")=={'op':'startup','enabled':True,'confirmed':True}
    s.consent('checkReleases')
    assert not page.evaluate("messages.some(m=>m.op==='openrelease'||m.op==='checkrelease')")
    s.loc('.check-release').click()
    expect(s.loc('.open-release')).to_be_enabled()
    assert page.evaluate("messages.at(-1)")=={'op':'checkrelease','confirmed':True}
    s.loc('.open-release').click()
    assert page.evaluate("messages.at(-1)")=={'op':'openrelease','confirmed':True}
    s.control('tray').evaluate("n=>n.scrollIntoView({block:'start'})")
    s.shot(path,'Settings')
    s.control('tray').click()
    assert not page.evaluate('model.settings.hideOnClose')
    s.click('Accounts')
    expect(s.loc('.hero .billing-source')).to_have_text('Live')
    expect(s.loc('.profile .billing-source').nth(1)).to_have_text('Cached')
    expect(s.loc('.recommend .smart-caution')).to_have_text('Payment overdue')
    s.shot(path,'Desktop')
    s.loc('.profile-title').nth(1).click()
    expect(s.loc('.billing-error')).to_contain_text('Too many')
    expect(s.loc('.billing-panel')).to_contain_text('Payment overdue')
    expect(s.loc('.billing-panel')).to_contain_text('Yes')
    expect(s.loc('.billing-panel')).to_contain_text('Off')
    s.loc('.request-billing').click()
    expect(s.loc('.billing-source')).to_have_text('Live')
    assert page.evaluate("messages.at(-1)")=={'op':'subscription','id':'preview-2','confirmed':True}
    s.shot(path,'Details')
    page.evaluate("""()=>{window.fail='subscription';window.diagnostic='do-not-show@example.org'}""")
    s.loc('.request-billing').click()
    s.loc('[role=alert]').wait_for()
    assert 'do-not-show' not in page.content()
    page.evaluate("window.fail=null")
    s.click('Back')
    s.loc('.profile-title').nth(2).click()
    assert s.loc('.billing-panel .value').all_inner_texts().count('Unknown')==2
    s.click('Accounts')
    page.evaluate("""()=>{
        model.accounts[1].subscriptionError='mismatch';
        model.accounts[2].subscription.active=false;
        model.settings.quick=true;
        eventFromHost({event:'refreshed'},{id:accountSwitchDesktop.id});
    }""")
    s.loc('.review-signin').wait_for()
    expect(s.loc('.recommend .smart-account')).to_have_count(0)
    s.loc('.profile .quick').first.click()
    s.loc('dialog[open]').wait_for()
    assert not page.evaluate("messages.some(m=>m.op==='switch')")
    s.click('Cancel')
    s.loc('.review-signin').click()
    expect(s.loc('.billing-panel')).to_contain_text('active Codex login differs')
    expect(s.loc('.recover-login')).to_be_visible()
    s.click('Accounts')
    s.loc('.privacy-toggle').click()
    assert not s.loc('.signal-line,.billing-source').count()
    for hidden in ('@','Team','Plus','Free','Inactive','overdue','Live'):
        assert hidden not in s.loc('main').inner_text(),hidden
    page.get_by_role('searchbox').fill('Plus')
    expect(s.loc('.profile')).to_have_count(0)
    page.get_by_role('searchbox').fill('')
    s.click('Smart Switch')
    assert 'Inactive' not in s.loc('main').inner_text()
    s.click('Accounts')
    page.evaluate("""()=>{
        delete model.accounts[1].subscriptionError;
        model.accounts[2].subscription.active=true;
    }""")
    s.loc('.privacy-toggle').click()
    s.click('Settings')
    s.control('quick').click()
    expect(s.control('quick')).not_to_be_checked()
    s.click('Accounts')
    s.loc('.hero .wallpaper-action').click()
    control=s.control('intensity')
    expect(control).to_be_enabled()
    assert control.get_attribute('min')=='0'
    s.control('overlay').click()
    expect(control).to_have_value('0')
    s.control('overlay').click()
    expect(control).to_have_value('22')
    control.fill('0')
    expect(s.control('overlay')).not_to_be_checked()
    assert s.loc('.style-photo').evaluate("e=>getComputedStyle(e).opacity")== '0'
    s.shot(path,'Editor')
    s.click('Save')
    expect(s.loc('.detail-head')).to_be_visible()
    assert page.evaluate("model.accounts[0].style.intensity===0&&!model.accounts[0].style.overlay&&model.accounts[0].style.hasWallpaper")
    assert page.evaluate("model.accounts[1].style.intensity===15&&model.accounts[1].style.overlay")
    s.click('Personalize')
    expect(control).to_have_value('0')
    control.fill('12')
    expect(s.control('overlay')).to_be_checked()
    assert s.loc('.style-photo').evaluate("e=>getComputedStyle(e).opacity")=='0.12'
    s.click('Save')
    s.click('Manage')
    s.loc('.manage-profile').nth(1).press('Alt+ArrowDown')
    expect(s.loc('.manage-profile').nth(2)).to_be_focused()
    assert page.evaluate("model.accounts[2].name==='Alex Morgan'")
    before=page.evaluate("messages.length")
    s.loc('.manage-profile').nth(2).press('Alt+ArrowDown')
    assert page.evaluate("messages.length")==before
    s.click('Accounts')
    for diagnostic in ('Current Codex login does not match this saved account.',
                       'Codex is still running. Quit from the tray.'):
        page.evaluate("d=>{window.fail='switch';window.diagnostic=d}",diagnostic)
        s.loc('.quick').first.click()
        expect(s.loc('dialog input[type=checkbox]')).to_have_count(1)
        expect(s.loc('dialog input[type=checkbox]')).not_to_be_checked()
        s.loc('dialog .primary').click()
        s.loc('[role=alert]').wait_for()
        if diagnostic.startswith('Current'):
            s.loc('.recover-login').click()
            expect(s.loc('dialog')).to_contain_text('Save the login currently open')
            s.click('Cancel')
            assert not page.evaluate("messages.some(m=>m.op==='register')")
        else:
            expect(s.loc('[role=alert]')).to_contain_text('quit Codex completely')
        s.click('Close')
    s.close()
    print('PASS quota groups, billing opt-in/cache/errors, tray controls, startup, update checks, zero opacity, privacy, provider boundaries and recovery')


def mac_checks(browser,origin,path):
    s=Fixture(browser,origin,mac=True,dark=True)
    s.click('Settings')
    for k in ('badge','window','low','startup'):
        expect(s.control(k)).to_be_enabled()
    assert not s.loc('[name=tray],[name=hideOnClose],[name=restoreProject],[name=widget]').count()
    assert 'Windows' not in s.loc('main').inner_text()
    s.click('Security & backups')
    expect(s.loc('.protection')).to_contain_text('Keychain')
    expect(s.loc('.backup-path')).to_contain_text('~/Library/Application Support/')
    assert 'Windows' not in s.loc('.protection').inner_text()
    expect(s.page.get_by_role('button',name='Set a PIN')).to_be_enabled()
    s.click('Accounts')
    s.shot(path,'Mac-dark')
    s.loc('.hero .wallpaper-action').click()
    assert not s.loc('[name=overlay],[name=intensity]').count()
    s.fit()
    s.close()
    s=Fixture(browser,origin,mac=True,native=False,width=398,height=510,surface='popup.html')
    s.page.goto(origin+'popup.html?offline=1')
    expect(s.loc('.welcome')).to_contain_text('Codex and Antigravity Account Switcher Setup.app')
    assert 'Windows' not in s.loc('.welcome').inner_text()
    s.close()
    print('PASS macOS menu, security, backups, profile controls and Chrome setup guidance')


def compact_checks(browser,origin,path):
    for lang in ('en','zh-CN','hi','it','es'):
        for surface,width,height in [('popup.html',398,510),('side.html',320,790)]:
            s=Fixture(browser,origin,native=False,width=width,height=height,
                      language=lang,surface=surface,dark=(width==398))
            s.loc('.brand .icon-settings').click()
            s.loc('.settings').wait_for()
            s.fit()
            assert not s.loc('[name=checkReleases],[name=hideOnClose],[name=startup]').count()
            s.consent('liveBilling')
            s.loc('.icon-back').click()
            s.loc('.hero .billing-source').wait_for()
            s.shot(path if lang=='en' else None,'Popup-dark' if width==398 else 'Compact')
            s.loc('.profile-title').nth(1).click()
            s.loc('.billing-panel').wait_for()
            s.fit()
            s.close()
    print('PASS five-language layout for popup and side panel with live, cached and unknown billing')


def refresh_checks(browser,origin):
    for native,mac in [(True,False),(True,True),(False,False)]:
        f=Fixture(browser,origin,native=native,mac=mac)
        p=f.page
        f.click('Refresh usage')
        p.wait_for_function("()=>document.querySelector('.hero .gauge.five .percent')?.textContent==='19%'")
        assert p.evaluate("!!model.refreshing && model.refreshing.done===1 && !document.querySelector('#app').inert")
        f.click('Refresh usage')
        assert p.evaluate("messages.filter(m=>m.op==='startrefresh').length===1")
        assert p.evaluate("messages.some(m=>m.op==='waitrefresh'&&m.seen===0)")
        p.evaluate("window.finishRefresh=true")
        p.wait_for_function("()=>!model.refreshing&&!document.querySelector('#message .spinner')")
        assert p.evaluate("messages.filter(m=>['status','waitrefresh'].includes(m.op)).length>=3")
        assert p.evaluate("!messages.some(m=>['switch','security'].includes(m.op))")
        f.close()
    print('PASS partial quota state, manual refresh deduplication, no interface lock, desktop and Chrome')


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--screenshots',type=Path)
    folder=parser.parse_args().screenshots
    if folder:
        folder.mkdir(parents=True,exist_ok=True)
    with FixtureServer(('127.0.0.1',0),partial(Silent,directory=str(ROOT))) as server:
        Thread(target=server.serve_forever,daemon=True).start()
        try:
            with sync_playwright() as pw:
                browser=pw.chromium.launch()
                try:
                    origin=f'http://127.0.0.1:{server.server_port}/'
                    refresh_checks(browser,origin)
                    desktop_checks(browser,origin,folder)
                    mac_checks(browser,origin,folder)
                    compact_checks(browser,origin,folder)
                finally:
                    browser.close()
        finally:
            server.shutdown()


if __name__=='__main__':
    main()
