"""End-to-end Windows desktop UI and worker with isolated fictional accounts.

The harness intercepts restart and provider calls before compilation. It never
installs anything or points the native store at the user's profile directories.
"""
from pathlib import Path
import json
import shutil
import subprocess
from tempfile import TemporaryDirectory
from uuid import uuid4

from flow_qa import build, fixture, PROJECT

DRIVER = r"""
const pause = () => new Promise(resolve=>setTimeout(resolve,80));
const $ = q=>document.querySelector(q);
let stage=0;
async function waitFor(check) {
    for(let i=0;i<48;i++) {
        if(check())return;
        await pause();
    }
    throw Error();
}
async function run() {
    async function ask(req) {
        const reply=await accountSwitchDesktop.sendMessage(req);
        if(!reply.ok || JSON.stringify(reply).includes('dummy-'))throw Error();
        return reply.state;
    }
    const active=who=>$('.profile.active')?.textContent.includes(who+'@example.test');
    stage=1;
    await waitFor(()=>active("taylor"));
    let data=await ask({op:'status'});
    if(!data.security.encrypted||data.settings.monitor||data.accounts.length!==2)throw Error();
    const id=data.accounts.find(a=>a.email==='alex@example.test').id;
    stage=2;
    const style={folder:"Work",label:"",accent:"#3345fa",overlay:false,matchTheme:false,intensity:17};
    await ask({op:"style",id,style});
    if((await ask({op:"status"})).accounts.find(a=>a.id===id).style.intensity!==17)throw Error();
    localStorage.setItem("account-switch.switch-preferences.v1",JSON.stringify({verify:true,launch:false,delay:false}));
    for(const who of ['alex','taylor']){
        stage++;
        await waitFor(()=>$('.profile:not(.active) .quick') && !$('#app[aria-busy="true"]'));
        $('.profile:not(.active) .quick').click();
        const force=$('dialog[open] .force input');
        if(!force || force.checked || document.querySelectorAll('dialog[open] input[type=checkbox]').length!==1)throw Error();
        $('dialog[open] .confirm-actions button:last-child').click();
        stage++;
        await waitFor(()=>active(who));
        const status=await ask({op:'status'});
        if(status.accounts.find(a=>a.active)?.email!==who+'@example.test')throw Error();
    }
    return true;
}
run().then(test=>chrome.webview.postMessage({test,stage})).catch(()=>chrome.webview.postMessage({test:false,stage}));
"""

def change(path,before,after):
    s=path.read_text("utf-8")
    if s.count(before)!=1:
        raise ValueError("Fixture needs updating for "+path.name)
    path.write_text(s.replace(before,after),"utf-8")

def run(root):
    src,prefix,env = build(root,"com.accountswitch.qa_"+uuid4().hex,prepare_only=True)
    shutil.copytree(PROJECT/"extension",root/"extension")
    shutil.copytree(PROJECT/"desktop",root/"desktop")
    (root/"desktop"/"check.js").write_text(DRIVER,encoding="utf-8")
    (root/"sandbox").mkdir()
    for who in ("alex","taylor"):
        (root/who).write_bytes(fixture(who))
    (src/"src/main.rs").write_text(prefix+r"""
fn main() -> Result<()> {
    let base=std::path::Path::new(env!("ISOLATED_TEST"));
    let db=Store{root:base.join("data"),active:base.join("sandbox")};
    for who in ["alex","taylor"] {
        std::fs::copy(base.join(who),base.join("sandbox/auth.json"))?;
        db.run(Request::Register{provider:store::Provider::Codex,confirmed:true})?;
    }
    desktop::run(&["--check-desktop".into()])
}
""",encoding="utf-8")
    app=src/"src/desktop.rs"
    change(app,'root: t.path().join("test"),','root: Path::new(env!("ISOLATED_TEST")).join("data"),')
    change(app,'active: t.path().join("fixture"),','active: Path::new(env!("ISOLATED_TEST")).join("sandbox"),')
    change(app,'Some(Store::local()?)','unreachable!("Local store unavailable in tests")')
    change(app,'if check && data["test"].is_boolean(){',
            'if check && data["test"].is_boolean(){eprintln!("stage {}",data["stage"]);')
    change(src/"src/desktop/worker.rs",'Request::Status {} | Request::History {} | Request::Diagnostics {}',
           'Request::Status {} | Request::History {} | Request::Style {..} | Request::Switch {..}')
    cmd=["cargo","build","--locked","--features","desktop","--bin","isolated-flow"]
    proc=subprocess.run(cmd,cwd=src,env=env,capture_output=True)
    if proc.returncode:
        raise RuntimeError(proc.stderr.decode(errors="replace")[-2000:])
    meta=json.loads(subprocess.check_output(["cargo","metadata","--locked","--features","desktop",
        "--format-version","1","--filter-platform","x86_64-pc-windows-gnu"],cwd=src,env=env))
    loader=next(p for p in meta["packages"] if p["name"]=="webview2-com-sys")
    shutil.copy2(Path(loader["manifest_path"]).parent/"x64/WebView2Loader.dll",root)
    exe=root/"desktop-flow.exe"
    shutil.copy2(Path(env["CARGO_TARGET_DIR"])/"debug/isolated-flow.exe",exe)
    result=subprocess.run([exe],cwd=root,timeout=55,capture_output=True)
    if result.returncode!=0:
        raise RuntimeError("Desktop check failed: "+result.stderr.decode(errors="replace")[-500:])
    assert json.loads(result.stdout)["passed"]
    assert (root/"events").read_text()=="close open close open "
    assert (root/"sandbox/auth.json").read_bytes()==fixture("taylor")
    assert len(list((root/"data/profiles").glob("*/login.dpapi")))==2
    assert not list((root/"data/profiles").glob("*/auth.json"))
    print("PASS WebView2 dashboard, encrypted profiles, per-profile opacity, consent, switch and return using simulated Codex")

if __name__=="__main__":
    with TemporaryDirectory(prefix="as-desktop-test-") as tmp:
        run(Path(tmp))
