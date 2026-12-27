"""Isolated Chrome downloads API check. No remote requests, signed files or installed host.

The fixture supplies bytes in memory and grants itself downloads inside a new
throwaway browser. It cannot run the downloaded installer. Use a trusted local
EXE from the private Windows kit.
"""
import base64
import hashlib
import json
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
from uuid import uuid4
from playwright.sync_api import sync_playwright

sys.path.insert(0,str(Path(__file__).resolve().parents[1]/'tools'))
from package import source,extension,EXE,DEV_ID

def main():
    payload=Path(sys.argv[1]).read_bytes()
    assert 100000<len(payload)<16*1024*1024 and payload.startswith(b"MZ")
    digest=hashlib.sha256(payload).hexdigest()
    url='https://updates.example.test/v0.2.0/'+EXE
    src=source()
    paired=extension(src,url,store=True)
    bare=json.loads(paired['manifest.json'])
    assert 'host_permissions' not in bare and 'downloads' not in bare['optional_permissions']
    files=extension(src,url,store=True,digest=digest)
    manifest=json.loads(files['manifest.json'])
    assert 'key' not in manifest and manifest['host_permissions']==['https://updates.example.test/*']
    assert 'storage' in manifest['permissions'] and 'downloads' in manifest['optional_permissions']
    manifest['key']=json.loads(src['extension/manifest.json'])['key']
    manifest['optional_permissions'].remove('downloads')
    manifest['permissions'].append('downloads')
    files['manifest.json']=json.dumps(manifest).encode()
    prod=b'com.accountswitch.connector'
    assert files['background.js'].count(prod)==1
    files['background.js']=files['background.js'].replace(prod,b'com.accountswitch.qa_'+uuid4().hex.encode())
    files['background.js']+=b"""
globalThis.fetch=async (u,o)=>{
  if(u!==installer || o.redirect!=='error'||o.credentials!=='omit')throw Error('Unexpected URL');
  return new Response(Uint8Array.from(atob(globalThis.fixtureBytes), c=>c.charCodeAt(0)));
};
globalThis.verifyInFixture=queueUpdate;
const realDownload=chrome.downloads.download.bind(chrome.downloads);
chrome.downloads.download=options=>{
  if(options.filename!=='Account-Switch-Setup.exe' || options.conflictAction!=='uniquify')throw Error('Wrong suggested filename');
  return realDownload(options);
};
"""
    with TemporaryDirectory(prefix='AS-hosted-') as folder, sync_playwright() as pw:
        tmp=Path(folder)
        ext=tmp/'test-extension'
        out=tmp/'download'
        out.mkdir()
        for name,data in files.items():
            f=ext/name
            f.parent.mkdir(exist_ok=True,parents=True)
            f.write_bytes(data)
        ctx=pw.chromium.launch_persistent_context(str(tmp/'browser'),channel='chromium',headless=True,
            accept_downloads=True,locale='en-US',args=[f'--disable-extensions-except={ext}',f'--load-extension={ext}',
            '--disable-background-networking','--disable-sync','--no-first-run','--host-resolver-rules=MAP * ~NOTFOUND'])
        try:
            worker=ctx.service_workers[0] if ctx.service_workers else ctx.wait_for_event('serviceworker',timeout=12000)
            assert worker.url=='chrome-extension://'+DEV_ID+'/background.js'
            ctx.browser.new_browser_cdp_session().send('Browser.setDownloadBehavior',dict(behavior='allow',downloadPath=str(out)))
            check="""async bytes=>{
                globalThis.fixtureBytes=bytes;
                await Promise.race([verifyInFixture(),new Promise((_,reject)=>setTimeout(()=>reject(Error('Timed out')),15000))]);
                return (await chrome.storage.local.get('verifiedConnector')).verifiedConnector;
            }"""
            assert worker.evaluate(check,base64.b64encode(payload).decode())==digest
            # CDP's download override can derive a generic 'download' filename
            # from the data URL. Verify the API's actual suggestion above and the
            # completed browser output independently of that harness override.
            saved=list(out.iterdir())
            assert len(saved)==1 and saved[0].is_file()
            assert saved[0].read_bytes()==payload
            print('Browser test output name',saved[0].name)
            print("PASS actual Chromium verified update save with in-memory bytes and no host access")
        finally:
            ctx.close()
if __name__=='__main__':
    main()
