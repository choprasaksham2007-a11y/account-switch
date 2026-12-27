"""Offline popup checks with a local fixture. Never starts the native connector.

Run with Python after installing playwright and its Chromium browser.
Optional --screenshots DIRECTORY captures only the fictional demo.
"""
import argparse
import functools
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from threading import Thread
from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parents[1] / 'extension'
parser = argparse.ArgumentParser()
parser.add_argument('--screenshots', type=Path)
args = parser.parse_args()
if args.screenshots:
    args.screenshots.mkdir(parents=True, exist_ok=True)

class Quiet(SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass
    def end_headers(self):
        self.send_header('Content-Security-Policy', "script-src 'self'; object-src 'none'; base-uri 'none'; frame-ancestors 'none'; connect-src 'none'")
        super().end_headers()

http = ThreadingHTTPServer(('127.0.0.1', 0),functools.partial(Quiet,directory=str(ROOT)))
Thread(target=http.serve_forever, daemon=True).start()
url = f'http://127.0.0.1:{http.server_port}/popup.html'
try:
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch()
        page = browser.new_page(viewport={'width':398,'height':590},color_scheme='light')
        page.set_default_timeout(2800)
        errors = []
        page.on('pageerror',lambda e: errors.append(str(e)))
        page.add_init_script("""window.calls=[];window.chrome={...window.chrome,
            runtime:{getManifest:()=>({version:'0.1.0'}), sendMessage:async msg=>{
                window.calls.push(msg);return msg.op==='connect' ? {ok:true,downloaded:true} : {ok:false,disconnected:true,error:'Missing connector'};
            }}};""")
        def shot(name):
            if args.screenshots:
                page.wait_for_timeout(180)
                page.screenshot(path=args.screenshots/(name+'.png'))
        def click(name):
            page.get_by_role('button',name=name,exact=True).first.click()
        def expect_fit():
            assert page.evaluate("""()=>[document.documentElement,...document.querySelectorAll('#app,header,.pane,footer,.search-bar,dialog[open]')].every(n=>n.scrollWidth<=n.clientWidth+1)""")
        def expect_focus(name):
            assert page.evaluate("document.activeElement.name")==name
        def expect_gauges():
            assert page.locator('.gauge').count()>0
            assert page.evaluate("""()=>[...document.querySelectorAll('.gauge')].every(g=>{
                const [label,bar,percent,stamp]=g.children;
                return label.getBoundingClientRect().left+label.scrollWidth+4<=bar.getBoundingClientRect().left &&
                    stamp.scrollWidth<=stamp.clientWidth && percent.scrollWidth<=percent.clientWidth;
            })""")
        page.goto(url)
        page.locator('.welcome').wait_for()
        shot('welcome')
        click('Connect Codex')
        page.get_by_text('Finish connecting').wait_for()
        assert page.evaluate('calls.map(x=>x.op)')==['status','connect']
        click('Try the demo')
        page.locator('.dashboard').wait_for()
        shot('dashboard')
        expect_fit()
        assert page.locator('.profile').count()==4
        click('Switch back')
        shot('confirm')
        click('Cancel')
        assert 'Design studio' in page.locator('.active').first.inner_text()
        click('Switch back')
        page.locator('dialog .primary').click()
        assert 'Personal' in page.locator('.active').first.inner_text()
        page.locator('input[type=search]').fill('noah')
        assert page.locator('.profile').count()==1
        page.locator('.profile-title').first.click()
        shot('detail')
        page.locator('.edit-note').fill('<img src=x onerror=alert(1)>')
        click('Save')
        assert page.locator('.profile .name').inner_text()=='<img src=x onerror=alert(1)>'
        assert not page.locator('.profile img').count()
        page.locator('.profile-title').first.click()
        page.locator('.edit-note').fill('🚀'*81)
        assert page.locator('.edit-note').input_value()=='🚀'*80
        page.locator('.edit-note').fill('Research')
        click('Save')
        page.locator('input[type=search]').fill('')
        click('Manage')
        shot('manage')
        page.locator('.manage-row').first.locator('.icon-pin').click()
        assert page.locator('.manage-row').first.locator('.pinned').count()
        page.locator('.manage-row').first.locator('.icon-moveDown').click()
        assert 'Personal' in page.locator('.manage-row').first.inner_text()
        page.locator('.manage-profile').nth(1).click()
        click('Remove account')
        click('Remove profile')
        assert page.locator('.manage-row').count()==3
        click('Add account')
        shot('add')
        page.locator('.add-choice').first.click()
        click('Add sample')
        assert page.locator('.profile').count()==4
        click('Settings')
        shot('settings')
        page.locator('input[name=autoReset]').click()
        click('Cancel')
        assert not page.locator('input[name=autoReset]').is_checked()
        expect_focus('autoReset')
        page.locator('input[name=autoReset]').click()
        click('Allow automatic use')
        assert page.locator('input[name=autoReset]').is_checked()
        expect_focus('autoReset')
        click('Activity log')
        assert page.locator('.log').count()
        click('Back')
        page.locator('select[name=theme]').select_option('dark')
        expect_focus('theme')
        page.keyboard.press('Tab')
        expect_focus('language')
        page.locator('select[name=language]').select_option('it')
        expect_fit()
        page.locator('select[name=language]').select_option('zh-CN')
        expect_fit()
        page.locator('select[name=language]').select_option('en')
        click('Back')
        assert page.evaluate('calls.length')==2
        page.goto(url+'?demo=1')
        page.locator('.dashboard').wait_for()
        assert page.evaluate('calls.length')==0
        page.emulate_media(color_scheme='dark')
        shot('dark')
        page.set_viewport_size({'width':320,'height':560})
        expect_fit()
        shot('mobile')
        assert not errors, errors
        print('PASS welcome, setup, demo isolation, switching, editing, removal, XSS, search, pinning, ordering, registration, settings, reset consent, log, localizations, themes, 320/398px widths')
        page.set_viewport_size({'width':398,'height':590})
        page.emulate_media(color_scheme='light')
        # Add five fictional accounts to test all list sizes with nine profiles.
        for _ in range(5):
            click('Add account')
            page.locator('.add-choice').last.click()
            click('Add sample')
        for rows in [3,5,8]:
            click('Settings')
            page.locator('select[name=rows]').select_option(str(rows))
            expect_focus('rows')
            click('Back')
            assert page.locator('.profile').count()==rows
            assert page.evaluate("Math.abs(document.querySelector('footer').getBoundingClientRect().bottom-590)")<=1
            shot('page-'+str(rows))
            seen=page.locator('.profile .name').all_text_contents()
            while not page.get_by_role('button',name='Next page').is_disabled():
                click('Next page')
                seen.extend(page.locator('.profile .name').all_text_contents())
            assert len(seen)==len(set(seen))==9
            click('Previous page')
            page.locator('input[type=search]').fill('noah')
            assert not page.locator('.pager').is_visible()
            page.locator('input[type=search]').fill('')
            assert page.locator('.pager').is_visible()
            expect_fit()
        for locale in ['en','it','zh-CN']:
            page.locator('.icon-settings').click()
            page.locator('select[name=language]').select_option(locale)
            expect_focus('language')
            page.locator('.icon-back').first.click()
            for width in [320,375,398]:
                page.set_viewport_size({'width':width,'height':588})
                expect_fit()
                expect_gauges()
                if width==375:shot('gauges-'+locale)
        assert page.evaluate('calls.length')==0
        click('退出演示')
        page.locator('.welcome').wait_for()
        assert page.url==url
        print('PASS 3/5/8 account pagination, focus continuity, localized gauges at 320/375/398 px and demo exit')
        page.goto(url)
        page.locator('.welcome').wait_for()
        # Replace native calls with a strict response fixture, including a stale profile.
        page.evaluate("""() => {
            const state={
                version:'0.1.0',log:[],settings:{},
                accounts:[
                    {id:'A',provider:'codex',email:'a@example.org',active:true,plan:'Old',validUntil:'2028-07-20T12:00:00Z',
                    usage:{weekly:0,plan:'Pro',validUntil:'2029-07-20T12:00:00Z',subscriptionCheckedAt:'2028-07-20T12:00:00Z',warning:'Review this reset'}},
                    {id:'B',provider:'codex',email:'b@example.org',error:'Refresh failed',usage:{five:0,weekly:100}},
                    {id:'C',provider:'antigravity',email:'c@example.org',error:'No access',usage:null}
                ]
            };
            chrome.permissions={request: async()=>false};
            chrome.runtime.sendMessage=async msg=>{
                calls.push(msg);
                if(msg.op==='settings')state.settings=msg.settings;
                if(msg.op==='login')state.busy='login';
                if(msg.op==='cancel')delete state.busy;
                if(msg.op==='switch'){
                    if(msg.id==='B')return {ok:false,error:'Simulated refusal'};
                    return {ok:true,state:{...state,message:'Reopen manually'}};
                }
                if(msg.op==='refresh'&&msg.id==='A')state.accounts[0].usage.validUntil=null;
                return {ok:true,state:structuredClone(state)};
            };
        }""")
        click('Check connection')
        page.locator('.dashboard').wait_for()
        assert page.locator('.active .percent').inner_text()=='0%'
        assert page.locator('.stale').count()==2
        assert page.locator('.unavailable').count()==1
        assert '2029' in page.locator('.active-meta').inner_text()
        assert 'Pro' in page.locator('.active-meta').inner_text()
        page.locator('.profile-title').first.click()
        page.get_by_text('Review this reset').wait_for()
        page.get_by_text('Subscription checked').wait_for()
        click('Refresh usage')
        assert not page.get_by_text('Valid until').count()
        click('Back')
        assert '2028' not in page.locator('.active-meta').inner_text()
        click('Switch account · b@example.org')
        assert not page.locator('.force input').is_checked()
        click('Cancel')
        assert not page.evaluate("calls.some(x=>x.op==='switch')")
        click('Switch account · b@example.org')
        page.locator('dialog .primary').click()
        assert page.evaluate("calls.at(-1)")=={'op':'switch','id':'B','confirmed':True,'force':False}
        page.get_by_text('Simulated refusal').wait_for()
        click('Switch account · b@example.org')
        page.locator('.force input').check()
        page.locator('dialog .primary').click()
        assert page.evaluate("calls.at(-1)")=={'op':'switch','id':'B','confirmed':True,'force':True}
        click('Switch account · c@example.org')
        assert not page.locator('.force input').count()
        page.locator('dialog .primary').click()
        assert 'Reopen manually' in page.locator('.alert.notice').inner_text()
        click('Close')
        page.locator('.profile-title').nth(1).click()
        click('Refresh usage')
        assert page.evaluate("calls.at(-1)")=={'op':'refresh','id':'B'}
        click('Back')
        click('Add account')
        page.locator('.add-choice').last.click()
        assert 'Background refresh is on by default.' in page.locator('dialog').inner_text()
        expect_fit()
        shot('consent')
        page.locator('dialog .primary').click()
        page.get_by_text('Finish signing in').wait_for()
        click('Cancel')
        assert page.evaluate("calls.at(-1)")=={'op':'cancel'}
        click('Settings')
        page.locator('select[name=low]').select_option('30')
        page.get_by_text('Allow Chrome notifications to turn on quota reminders.').wait_for()
        assert page.locator('select[name=low]').input_value()=='0'
        expect_focus('low')
        page.evaluate("chrome.permissions.request=async()=>true")
        page.locator('select[name=low]').select_option('30')
        assert page.evaluate("calls.at(-1).settings.low")==30
        page.locator('input[name=monitor]').click()
        click('Back')
        click('Add account')
        page.locator('.add-choice').first.click()
        assert 'Background refresh' not in page.locator('dialog').inner_text()
        click('Cancel')
        click('Back')
        for locale in ['it','zh-CN']:
            page.locator('.icon-settings').click()
            if not page.locator('input[name=monitor]').is_checked():
                page.locator('input[name=monitor]').click()
            page.locator('select[name=language]').select_option(locale)
            page.locator('.icon-back').first.click()
            page.set_viewport_size({'width':320,'height':500})
            page.locator('footer .primary').click()
            page.locator('.add-choice').first.click()
            expect_fit()
            shot('consent-'+locale)
            page.locator('dialog .plain').click()
            page.locator('.icon-back').first.click()
        assert not errors, errors
        print('PASS mocked native messages, force consent, failure recovery, zero quota, stale status, provider controls, sign-in cancellation and notification permissions')
        browser.close()
finally:
    http.shutdown()
    http.server_close()
