"""Exercise the switch and return path with fake profiles and a simulated Desktop.

Builds a disposable Rust test harness. Only its private, randomly named host is
registered. No real credentials or provider commands are used. The optional
--check-layer mode reads visible Codex geometry and uses a 64 x 40
surface outside the virtual desktop. It never draws in a visible location.
Run after private_qa.py on Windows with cargo and Playwright installed.
"""
import base64
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory
from uuid import uuid4
from zipfile import ZipFile
from private_qa import temporary_host, sync_playwright, PROD, ORIGIN, SETUP

PROJECT=Path(__file__).resolve().parents[1]
CHECK_LAYER="--check-layer" in sys.argv[2:]
def fixture(who):
    claim={"email":who+"@example.test","https://api.openai.com/auth":{
        "chatgpt_account_id":"workspace-"+who,"chatgpt_user_id":"test-"+who,"chatgpt_plan_type":"team"}}
    encoded=base64.urlsafe_b64encode(json.dumps(claim).encode()).decode().rstrip("=")
    return json.dumps({"auth_mode":"chatgpt","OPENAI_API_KEY":None,
        "tokens":{"id_token":"dummy."+encoded+".test","access_token":"dummy-access",
                  "refresh_token":"dummy-"+who,"account_id":"workspace-"+who},
        "last_refresh":"2026-01-01T10:00:00Z"}).encode()

def build(root,installer_probe,*,prepare_only=False):
    src=PROJECT/"connector"
    test=root/"harness"
    code=shutil.copytree(src/"src",test/"src")
    for f in ["Cargo.lock","Cargo.toml","app.rc","icon.ico","build.rs"]:
        shutil.copy2(src/f,test/f)
    with (test/"Cargo.toml").open("a") as f:
        f.write('\n[[bin]]\nname="isolated-flow"\npath="src/main.rs"\n')
    plat=code/"platform.rs"
    original=plat.read_text("utf-8")
    start=original.index("fn install_dir()")
    end=original.index("fn installed_binary(")
    assert start<end
    original=original[:start]+r'''
fn install_dir() -> Result<PathBuf> {
    Ok(Path::new(env!("ISOLATED_TEST")).join("test-connector"))
}
'''+original[end:]
    exports="pub use os::{benchmark_discovery, close_desktop, confirm, reopen_desktop, show_message};"
    assert original.count(exports)==1
    plat.write_text(original.replace(exports, r"""
pub use os::{benchmark_discovery, confirm, show_message};
fn mark(name:&str) -> Result<()> {
    let file=Path::new(env!("ISOLATED_TEST")).join("events");
    fs::OpenOptions::new().create(true).append(true).open(file)?.write_all(name.as_bytes())?;
    Ok(())
}
pub fn close_desktop(_force:bool) -> Result<bool> { mark("close ")?; Ok(true) }
pub fn reopen_desktop() -> Result<()> { mark("open ")?; Ok(()) }
"""),encoding="utf-8")
    # Never let this fixture call a provider. The real post-switch path must
    # check the active login without consuming an automatic reset.
    usage=code/"codex"/"usage.rs"
    body=usage.read_text("utf-8")
    signature=body[body.index("pub fn usage("):body.index("{", body.index("pub fn usage("))+1]
    assert body.count(signature)==1 and "reset:" in signature and "reuse:" in signature
    usage.write_text(body.replace(signature, signature+r"""
    let root=Path::new(env!("ISOLATED_TEST"));
    ensure!(home==root.join("sandbox") && reset.is_none() && reuse.is_none(),"Unexpected check");
    ensure!(!root.join("offline").exists(),"Offline fixture");
    Ok(json!({"thirty":56,"consumed":0}))
}
""" + signature.replace("pub fn usage(", "fn unused_usage(")),encoding="utf-8")
    # Keep the byte framing, transport, store and switch code. Replace the
    # entry point to avoid any home/installer path, even if invoked directly.
    main=code/"main.rs"
    prefix=main.read_text("utf-8").split("fn execute(")[0]
    assert "fn allowed(" in prefix and "fn main(" not in prefix
    assert prefix.count(PROD)==1
    prefix=prefix.replace(PROD,installer_probe)
    marker="fn request(&mut self,"
    assert prefix.count(marker)==1
    boundary=prefix.index("{",prefix.index(marker))+1
    prefix=prefix[:boundary]+"""
        ensure!(matches!(req,Request::Status{} | Request::Switch{..} | Request::Note{..} |
            Request::History{}|Request::Style{..}|Request::Asset{..}|Request::Settings{..}|
            Request::Security{..}|Request::Companion{..}|
            Request::Register{provider:store::Provider::Codex,..}),"Unsupported in test harness.");
    """+prefix[boundary:]
    main.write_text(prefix+r"""
fn main() -> Result<()> {
    let first=std::env::args().nth(1);
    if first.as_deref()==Some("--stage-fixture") {
        platform::install(EXTENSION)?;
        return Ok(());
    }
    if first.as_deref()==Some("--remove-fixture") {
        return platform::uninstall();
    }
    ensure!(allowed(&std::env::args().skip(1).collect::<Vec<_>>()),"Test origin only.");
    let base=std::path::Path::new(env!("ISOLATED_TEST"));
    let db=Store{root:base.join("data"),active:base.join("sandbox")};
    Host{db,login:None,refresh:None,warm:Default::default()}.serve(io::stdin().lock(),io::stdout())
}
""",encoding="utf-8")
    # This harness cannot put an image over any real window, change
    # desktop settings or start Codex. Real DPAPI and the native profile
    # file paths remain scoped to this temp folder.
    companion=code/"companion"/"windows.rs"
    visual=companion.read_text("utf-8")
    tracker=code/"companion"/"windows"/"tracking.rs"
    tracking=tracker.read_text('utf-8')
    assert tracking.count('platform::verified_desktop(pid)')==1
    if CHECK_LAYER:
        assert visual.count('let mut ui = Status::default();')==1
        assert visual.count('ui.draw(&layer, &widget);')==1
        visual=visual.replace('let mut ui = Status::default();',
            'let mut ui=Status{offscreen_test:true,..Status::default()};')
        visual=visual.replace('ui.draw(&layer, &widget);',r"""
        ui.draw(&layer, &widget);
        if let Some((target,x,y,w,h))=ui.prev_bounds {
            unsafe {
                let mut alpha=0u8;
                let flags=GetWindowLongPtrW(layer.0,GWL_EXSTYLE) as u32;
                let needed=WS_EX_NOACTIVATE|WS_EX_TRANSPARENT|WS_EX_LAYERED;
                if w==64 && h==40 && x+w<GetSystemMetrics(SM_XVIRTUALSCREEN)
                    && y+h<GetSystemMetrics(SM_YVIRTUALSCREEN)
                    && ui.watch.is_some() && PAINTED.get() && IsWindowVisible(layer.0)!=0
                    && tracking::eligible(target as HWND)
                    && ((GetForegroundWindow() as usize)==target && !behind_target(layer.0,target)
                        || (GetForegroundWindow() as usize)!=target && tracking::adjacent(layer.0,target as HWND))
                    && flags & needed==needed
                    && GetLayeredWindowAttributes(layer.0,null_mut(),&mut alpha,null_mut())!=0
                    && alpha==128{
                    let out=Path::new(env!("ISOLATED_TEST")).join("layer-ok");
                    if !out.exists(){std::fs::write(out,b"verified")?;}
                }
            }
        }""")
    else:
        tracker.write_text(tracking.replace('platform::verified_desktop(pid)','false'),encoding='utf-8')
    companion.write_text(visual,encoding='utf-8')
    env=os.environ.copy()
    env.pop("ACCOUNT_SWITCH_EXTENSION_ID",None)
    env["ISOLATED_TEST"]=str(root)
    env["CARGO_TARGET_DIR"]=str(Path(env.get("CARGO_TARGET_DIR",src/"target")).resolve())
    if prepare_only:
        return test, prefix, env
    p=subprocess.run(["cargo","build","--bin","isolated-flow","--locked"],cwd=test,env=env,capture_output=True)
    if p.returncode:
        raise RuntimeError(p.stderr.decode(errors="replace")[-2400:])
    shutil.copy2(Path(env["CARGO_TARGET_DIR"])/"debug"/"isolated-flow.exe",root/SETUP)

def exercise_install(root,name):
    import winreg
    path=r"Software\Google\Chrome\NativeMessagingHosts" + "\\" + name
    def absent():
        try:
            winreg.OpenKey(winreg.HKEY_CURRENT_USER,path).Close()
            return False
        except FileNotFoundError:
            return True
    if not name.startswith("com.accountswitch.qa_") or not absent():
        raise RuntimeError("Unexpected test registration")
    folder=root/"test-connector"
    binary=folder/"account-switch.exe"
    config=folder/(name+".json")
    try:
        for _ in range(2):
            subprocess.run([root/SETUP,"--stage-fixture"],check=True,timeout=10)
            assert binary.read_bytes()==(root/SETUP).read_bytes()
            host=json.loads(config.read_bytes())
            assert host["name"]==name and host["allowed_origins"]==[ORIGIN]
            assert Path(host["path"])==binary and host["type"]=="stdio"
            with winreg.OpenKey(winreg.HKEY_CURRENT_USER,path) as k:
                assert Path(winreg.QueryValueEx(k,"")[0])==config
    finally:
        subprocess.run([root/SETUP,"--remove-fixture"],check=True,timeout=10)
    assert absent() and not config.exists() and not binary.exists()
    print("PASS isolated install, reinstall, native manifest, HKCU registration and removal")

def run(root,pw):
    ext=root/"extension"
    name="com.accountswitch.qa_"+uuid4().hex
    file=ext/"background.js"
    body=file.read_text("utf-8")
    assert body.count(PROD)==1
    file.write_text(body.replace(PROD,name),encoding="utf-8")
    (root/"sandbox").mkdir()
    live=root/"sandbox"/"auth.json"
    log=root/"events"
    with temporary_host(root,name):
        ctx=pw.chromium.launch_persistent_context(str(root/"browser"),channel="chromium",
            args=[f"--disable-extensions-except={ext}",f"--load-extension={ext}",
                  "--disable-background-networking","--disable-sync","--no-first-run"],
            headless=True,locale="en-US")
        try:
            worker=ctx.service_workers[0] if ctx.service_workers else ctx.wait_for_event("serviceworker",timeout=7000)
            assert worker.url==ORIGIN+"background.js"
            page=ctx.pages[0]
            page.set_default_timeout(6000)
            page.goto(ORIGIN+"popup.html")
            def button(name):
                return page.get_by_role("button",name=name,exact=True)
            def check(who):
                try:
                    page.locator(".profile.active").filter(has_text=who).first.wait_for(timeout=12000)
                except Exception:
                    print('Isolated view',page.locator('body').inner_text()[:610], 'restart markers',log.read_text() if log.exists() else 'empty')
                    raise
                assert live.read_bytes()==fixture(who)
                data=page.evaluate("()=>chrome.runtime.sendMessage({op:'status'})")
                assert "dummy-" not in json.dumps(data) and data["ok"]
                assert [a["email"] for a in data["state"]["accounts"] if a["active"]]==[who+"@example.test"]
            for who in ["alex","taylor"]:
                live.write_bytes(fixture(who))
                button("Add account").click()
                page.locator(".add-choice").filter(has_text="Save current login").click()
                button("Save current login").click()
                check(who)
            print("PASS two isolated registrations, active identity, public metadata only")
            def rpc(payload):
                out=page.evaluate("payload=>chrome.runtime.sendMessage(payload)",payload)
                assert out.get("ok"),out.get("error")
                return out["state"]
            before=rpc({"op":"status"})
            left=next(a["id"] for a in before["accounts"] if not a["active"])
            image="data:image/jpeg;base64,"+base64.b64encode((ext/"assets"/"summit.jpg").read_bytes()).decode()
            style={"label":"","folder":"Work","slot":1,"accent":"#3345fa","overlay":True,"matchTheme":True,"intensity":9}
            styled=rpc({"op":"style","id":left,"style":style,"wallpaper":image})
            assert "data:image" not in json.dumps(styled)
            assert rpc({"op":"asset","kind":"wallpaper","id":left})["asset"]==image
            assert before["security"]["encrypted"] and not before["settings"]["monitor"]
            assert not list((root/"data/profiles").glob("*/auth.json"))
            assert len(list((root/"data/profiles").glob("*/login.dpapi")))==2
            cfg=root/"sandbox"/"config.toml"
            original="""# isolated settings
model = "example"
appearanceTheme = "system"
"""
            cfg.write_text(original,encoding="utf-8")
            print("PASS photo round trip over native messaging and DPAPI protection of both logins")
            page.locator(".profile:not(.active) .quick").first.click()
            def red_only():
                dialog=page.locator('dialog[open]')
                dialog.wait_for()
                assert dialog.locator('input[type="checkbox"]').count()==1
                force=dialog.locator('.force input')
                assert force.is_visible() and not force.is_checked()
                color=force.evaluate('i=>getComputedStyle(i).accentColor')
                assert color.startswith('rgb(') and int(color[4:].split(',')[0])>150, color
                return force
            red_only().check()
            button("Cancel").click()
            check("taylor")
            assert not log.exists()
            page.locator(".profile:not(.active) .quick").first.click()
            red_only()
            button("Switch account").click()
            check("alex")
            assert "Account switched" in page.locator("#message").inner_text()
            assert log.read_text()=="close open "
            assert 'appearanceDarkChromeTheme' in cfg.read_text() and '#3345fa' not in cfg.read_text()
            assert len(rpc({"op":"history"})["history"]["switches"])==1
            assert rpc({"op":"status"})["accounts"][0]["style"]["hasWallpaper"]
            print("PASS profile-specific native colors applied in a sandbox, context preserved")
            page.reload()
            check("alex")
            page.goto(ORIGIN+"popup.html?view=dashboard")
            check("alex")
            def prefs():
                return page.evaluate("()=>JSON.parse(localStorage.getItem('account-switch.switch-preferences.v1'))")
            button("Settings").click()
            for key in ('verifyLive','launchOn','delaySwitch'):
                assert not page.locator('[name="'+key+'"]').is_checked()
            page.locator('[name="verifyLive"]').check()
            page.locator('[name="delaySwitch"]').check()
            assert prefs()==dict(verify=True,launch=False,delay=True)
            button("Back").click()
            page.reload()
            check("alex")
            def delayed():
                button("Switch back").click()
                red_only()
                button("Switch account").click()
                page.locator(".switch-remaining").wait_for()
            delayed()
            button("Cancel").click()
            assert log.read_text()=="close open " and live.read_bytes()==fixture('alex')
            delayed()
            page.locator('.switch-remaining').wait_for(state='detached',timeout=17000)
            check("taylor")
            print("PASS dashboard countdown cancels cleanly and retries exactly once")
            assert "Codex confirmed the new login" in page.locator(".alert.notice").first.inner_text()
            assert page.locator(".profile.active progress[aria-label='30d left']").first.get_attribute("value")=="56"
            assert log.read_text()=="close open close open "
            assert cfg.read_text(encoding="utf-8")==original, "Codex preferences did not return to previous values"
            print("PASS cancel, confirmed switch, reload, switch back, exact file contents and simulated restart order")
            button("Settings").click()
            assert page.locator('[name="verifyLive"]').is_checked()
            assert not page.locator('[name="launchOn"]').is_checked()
            page.locator('[name="delaySwitch"]').uncheck()
            assert prefs()==dict(verify=True,launch=False,delay=False)
            button("Back").click()
            print("PASS one red unchecked force option per attempt, persistent dashboard preferences without force consent")
            (root/"offline").touch()
            button("Switch back").click()
            red_only()
            button("Switch account").click()
            check("alex")
            assert "Live usage could not be verified" in page.locator(".alert.notice").first.inner_text()
            assert log.read_text()=="close open close open close open "
            page.reload()
            check("alex")
            print("PASS opt-in verification, 30-day usage, committed switch preserved after offline verification")
            # Use a real chrome-extension page and the fixture host for the full
            # editor, including canvas conversion, color preferences and lock.
            page.goto(ORIGIN+"popup.html?view=dashboard#personalize/"+left)
            try:
                page.locator('#app[data-page="personalize"]').wait_for(timeout=10000)
            except Exception:
                print('Dashboard navigation test',page.url,page.locator('body').inner_text()[:460])
                raise
            assert "#" not in page.url
            page.locator('button[data-preset="tide"]').click()
            page.locator('.scene[aria-pressed=true][data-preset="tide"]').wait_for()
            page.locator('input[name=intensity]').fill('50')
            assert page.locator('input[name=overlay]').is_checked()
            assert page.locator('input[name=matchTheme]').is_checked()
            button('Save').click()
            page.locator('#app[data-page="detail"]').wait_for()
            current=rpc({"op":"status"})
            target=next(a for a in current["accounts"] if a["active"])
            assert target["style"]["preset"]=="tide" and target["style"]["intensity"]==50 and target["style"]["accent"].lower()=="#087f72"
            picture=rpc({"op":"asset","kind":"wallpaper","id":left})["asset"]
            assert picture!=image and picture.startswith("data:image/jpeg;base64,")
            assert (rpc({"op":"asset","kind":"wallpaper","id":next(a["id"] for a in current["accounts"] if not a["active"])})["asset"]) is None
            assert live.read_bytes()==fixture('alex')
            assert log.read_text()=="close open close open close open "
            print("PASS desktop editor > real MV3 page > Rust, independent picture per account with no restart on save")
            if CHECK_LAYER:
                import time
                for _ in range(70):
                    if (root/'layer-ok').exists():break
                    time.sleep(.1)
                assert (root/'layer-ok').exists(),"No verified offscreen layer. Make sure a Codex window is open and restored."
                print("PASS Chrome-launched native host, offscreen paint, above verified Codex, 128/255 alpha, focus preserved")
            rpc({"op":"security","action":"enablepin","confirmed":True,"pin":"245681"})
            page.reload()
            check("alex")
            panel=ctx.new_page()
            panel.goto(ORIGIN+'side.html')
            panel.locator('.profile.active').first.wait_for()
            locked=rpc({"op":"security","action":"lock","confirmed":True})
            assert locked["locked"] and locked["accounts"]==[] and locked["log"]==[]
            for view in [panel,page]:
                view.locator('#app[data-page="locked"]').wait_for()
                assert "example.test" not in view.content()
            assert worker.evaluate("()=>chrome.action.getBadgeText({})")==""
            assert not page.evaluate("id=>chrome.runtime.sendMessage({op:'asset',id,kind:'wallpaper'})",left)["ok"]
            panel.locator('.unlock-form input').fill('245681')
            panel.get_by_role("button",name="Unlock",exact=True).click()
            panel.locator('.profile.active').first.wait_for()
            assert live.read_bytes()==fixture('alex')
            print("PASS native PIN on two Chrome surfaces, badge cleared, photo denied while locked, login unchanged")
            # Exercise all five bundled scenes with unique temporary identities.
            # No provider, real Desktop restart or user's live profile is used.
            panel.close()
            (root/"offline").unlink()
            expected={}
            for who in ["sam","kim","jules"]:
                live.write_bytes(fixture(who))
                rpc({"op":"register","provider":"codex","confirmed":True})
            profiles=rpc({"op":"status"})['accounts']
            assert len(profiles)==5 and len(list((root/"data/profiles").glob("*/login.dpapi")))==5
            for account,preset in zip(profiles,['tide','grove','summit','aurora','dune']):
                who=account['email'].split('@')[0]
                photo='data:image/jpeg;base64,'+base64.b64encode((ext/'assets'/(preset+'.jpg')).read_bytes()).decode()
                st=dict(account['style'],preset=preset,intensity=50,overlay=True,matchTheme=False)
                ack=rpc({"op":"style","id":account["id"],"style":st,"wallpaper":photo})
                assert 'data:image' not in json.dumps(ack)
                expected[who]=(preset,photo)
            assert len({p[1] for p in expected.values()})==5
            assert live.read_bytes()==fixture('jules')
            assert log.read_text()=="close open "*3
            page.reload()
            check("jules")
            def open_sam():
                row=page.locator('.profile:not(.active)').filter(has_text='sam').first
                row.locator('button.wallpaper-action').click()
                page.locator('#app[data-page="personalize"]').wait_for()
                return page.locator('input[name=intensity]')
            def select_strength(strength):
                slider=open_sam()
                slider.fill(str(strength))
                assert page.locator('.opacity-field output').inner_text()==str(strength)+'%'
                button("Save").click()
                page.locator('#app[data-page="detail"]').wait_for()
                page.reload()
                check('jules')
                for a in rpc({'op':'status'})['accounts']:
                    is_sam=a['email']=='sam@example.test'
                    assert a['style']['intensity']==(strength if is_sam else 50)
                    assert a['style']['overlay']==(strength>0 if is_sam else True)
                    assert a['style']['preset']==expected[a['email'].split('@')[0]][0]
                row=page.locator('.profile:not(.active)').filter(has_text='sam').first
                assert row.locator('.saved-opacity').inner_text()==str(strength)+'%'
            select_strength(0)
            assert open_sam().input_value()=='0'
            assert not page.locator('input[name=overlay]').is_checked()
            page.reload()
            check('jules')
            print('PASS 0% survives reload with overlay off and picture retained for one profile')
            select_strength(17)
            slider=open_sam()
            assert slider.input_value()=='17'
            slider.fill('34')
            button('Back').click()
            page.reload()
            check('jules')
            assert open_sam().input_value()=='17'
            page.reload()
            check('jules')
            select_strength(50)
            assert live.read_bytes()==fixture('jules') and log.read_text()=="close open "*3
            print('PASS choose inactive account opacity, save, reload, cancel a change and restore without affecting the other four accounts')
            for who in ["sam","alex","taylor","kim","jules"]:
                page.locator('.profile:not(.active)').filter(has_text=who).locator('.quick').first.click()
                red_only()
                button('Switch account').click()
                check(who)
                active=next(r for r in rpc({'op':'status'})['accounts'] if r['active'])
                assert active['style']['intensity']==50 and active['style']['overlay']
                assert active['style']['preset']==expected[who][0]
                assert rpc({'op':'asset','id':active['id'],'kind':'wallpaper'})['asset']==expected[who][1]
                assert 'Codex confirmed the new login' in page.locator('.alert.notice').first.inner_text()
                page.locator('.hero img.painted-wallpaper').wait_for(state='attached')
                page.wait_for_function("data=>document.querySelector('.hero img.painted-wallpaper')?.src===data",arg=expected[who][1])
            assert log.read_text()=="close open "*8
            page.reload()
            check('jules')
            button('Personalize').click()
            page.locator('.scene[aria-pressed=true][data-preset="'+expected['jules'][0]+'"]').wait_for()
            assert page.locator('input[name=intensity]').input_value()=='50'
            print("PASS five separate encrypted profiles, exact scene bytes at 50% across five verified simulated switches, editor selection on reload")
        finally:
            ctx.close()

if __name__=="__main__":
    with TemporaryDirectory(prefix="AS-flow-") as temp:
        root=Path(temp)
        with ZipFile(sys.argv[1]) as z:
            z.extractall(root,[p for p in z.namelist() if p.startswith("extension/")])
        installer_probe="com.accountswitch.qa_"+uuid4().hex
        build(root,installer_probe)
        exercise_install(root,installer_probe)
        with sync_playwright() as pw:
            run(root,pw)

