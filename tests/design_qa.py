"""Regression checks for the 0.2.1 account list with a fixed clock and fictional data."""
from datetime import datetime, timezone
from functools import partial
from http.server import ThreadingHTTPServer
from threading import Thread
from playwright.sync_api import sync_playwright
from ui_next_qa import ROOT, Silent

START=datetime(2026,4,18,18,20,tzinfo=timezone.utc)
MODEL="""
window.usageModel={
  version:'0.2.1',platform:'windows',settings:{language:'en',monitor:false,rows:5},accounts:[
    {id:'a',email:'a@example.test',name:'Studio',usage:{five:70,weekly:46,resetFive:'2026-04-18T19:55:00Z',resetWeekly:'2026-04-25T18:20:00Z'},active:true},
    {id:'b',email:'b@example.test',name:'Personal',usage:{five:0,weekly:100,resetFive:'2026-04-18T18:21:08Z',resetWeekly:'2026-04-19T18:20:00Z'}},
    {id:'c',email:'c@example.test',name:'Other',usage:{five:12,weekly:23,resetFive:'invalid',resetWeekly:null}},
    {id:'d',email:'d@example.test',name:'Monthly',usage:{thirty:87,resetThirty:'2026-05-18T21:45:00Z'}},
    {id:'e',email:'e@example.test',name:'Awaiting data',usage:{}}
  ].map(a=>({...a,style:{},provider:'codex',updatedAt:'2026-04-18T18:16:00Z'})),log:[]};
window.operations=[];
window.chrome={...window.chrome,runtime:{id:'mock',getManifest:()=>({version:'0.2.1'}),
    onMessage:{addListener(){}},sendMessage:async m=>{
      operations.push(m.op);
      if(m.op==='history')return {ok:true,state:{history:{samples:[],switches:[]}}};
      if(m.op==='settings')usageModel.settings=m.settings;
      return {ok:true,state:structuredClone(usageModel)};
    }}};
"""
def test(browser,origin,surface,width,height,palette):
    page=browser.new_page(locale='en-US',timezone_id='Asia/Kolkata',color_scheme=palette,
        reduced_motion='reduce',viewport={'width':width,'height':height})
    page.set_default_timeout(4000)
    errors=[]
    page.on('pageerror',lambda e:errors.append(str(e)))
    page.add_init_script(MODEL)
    page.clock.install(time=START)
    page.goto(origin+surface)
    page.locator('.hero .five .reset-clock').wait_for()
    page.evaluate("()=>document.fonts.ready")
    items=page.locator('.dashboard .profile')
    assert items.count()==5, (items.count(),surface,page.locator("main").inner_text()[:190])
    def row(name):
        return items.filter(has=page.get_by_text(name,exact=True)).first
    def shown(who,selector,value):
        tag=row(who).locator(selector)
        assert tag.is_visible() and tag.inner_text()==value, (who,selector,tag.all_text_contents(),value,width)
        assert tag.evaluate("""n=>{
            const b=n.getBoundingClientRect(), g=n.closest('.gauge').getBoundingClientRect();
            return b.left>=g.left-1 && b.right<=g.right+1 && b.top>=g.top-1 && b.bottom<=g.bottom+1
                && n.clientWidth>=n.scrollWidth-1 && b.right<=innerWidth+1;
        }"""),(surface,width,who,selector)
    shown('Studio','.five .reset-clock','01:25')
    shown('Studio','.five .countdown','1h 35m')
    shown('Studio','.weekly .reset-clock','Apr 25, 23:50')
    shown('Personal','.five .percent','0%')
    shown('Personal','.five .reset-clock','23:51')
    shown('Personal','.five .countdown','2m')
    shown('Monthly','.thirty .reset-clock','May 19, 03:15')
    assert not row('Monthly').locator('.five').count()
    assert not row('Other').locator('time').count()
    assert row('Other').locator('.five .stamp').inner_text()=='—'
    assert not row('Awaiting data').locator('.gauge').count()
    assert page.locator('.calendar').count()==0
    assert page.evaluate("()=>document.fonts.check('14px \"DM Sans\"')")
    page.clock.fast_forward(61000)
    shown('Studio','.five .countdown','1h 34m')
    shown('Personal','.five .countdown','1m')
    page.clock.fast_forward(11000)
    shown('Personal','.five .due .countdown','Check now')
    shown('Personal','.five .percent','0%')
    assert set(page.evaluate('operations'))<={'status','history'},page.evaluate('operations')
    assert not errors,errors
    page.close()
    print('PASS',surface,width,palette,'local reset after midnight, live countdown, due, missing data and 30-day profile')

if __name__=='__main__':
    with ThreadingHTTPServer(('127.0.0.1',0),partial(Silent,directory=str(ROOT))) as server:
        Thread(target=server.serve_forever,daemon=True).start()
        try:
            with sync_playwright() as pw:
                browser=pw.chromium.launch()
                try:
                    for surface,width,height in [('popup.html',398,510),('side.html',320,698),('popup.html?view=dashboard',1280,840)]:
                        for palette in ('light','dark'):
                            test(browser,f'http://127.0.0.1:{server.server_port}/',surface,width,height,palette)
                finally:browser.close()
        finally:server.shutdown()
