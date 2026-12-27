"""Offline release gate checks. No downloads, uploads, signing or user accounts."""
from pathlib import Path
import json
import sys
from playwright.sync_api import sync_playwright

sys.path.insert(0,str(Path(__file__).resolve().parents[1]/'tools'))
from publisher import TEMPLATE, EXE, DEV_ID, VERSION, page, metadata, public_url, check_files
from package import extension, source, sha

def denied(call,*args):
    try:call(*args)
    except (ValueError,SystemExit,FileNotFoundError):return
    raise AssertionError('Release gate accepted an invalid input.')

def run():
    sample=dict(publisher='Sample & <text>',support_email='support@publisher.tld',
        support_url='https://publisher.tld/help',privacy_url='https://publisher.tld/privacy',
        hosting_provider='Hosting sample',host_privacy_url='https://publisher.tld/policy',
        host_data_handling='Example hosting disclosure for a rendering test only.',
        store_id='abcdefghijklmnopabcdefghijklmnop',setup_url='https://publisher.tld/v'+VERSION+'/'+EXE,
        signer_thumbprint='0'*40)
    assert set(sample)==set(json.loads(TEMPLATE.read_text('utf8')))
    denied(metadata,json.loads(TEMPLATE.read_text('utf8')))
    for k in sample:denied(metadata,dict(sample,**{k:''}))
    denied(metadata,dict(sample,store_id=DEV_ID))
    denied(metadata,dict(sample,store_id='bad'))
    denied(metadata,dict(sample,support_email='bad'))
    denied(metadata,dict(sample,signer_thumbprint='0123'))
    for url in ('http://publisher.tld','https://localhost','https://127.0.0.1/foo',
                'https://192.168.1.9/', 'https://test.local','https://example.com',
                'https://user@example.org','https://x.tld/file?param=foo','https://x.tld/#secret',
                'https://x.tld/../dir','https://x.tld:80/file','https://*.tld','https://a.tld/a\\b'):
        denied(public_url,url)
    assert metadata(sample)==sample
    preview=page().decode()
    final=page(sample).decode()
    assert 'Private preview' in preview and 'Private preview' not in final
    assert 'Limited Use' in final and 'Sample &amp; &lt;text&gt;' in final and 'mailto:' in final
    assert 'host_data_handling' not in final and sample['host_data_handling'] in final
    assert 'This draft' not in final and 'For this private preview' not in final
    assert '<script' not in final and '<img' not in final
    files=extension(source(),sample['setup_url'],store=True,digest=sha(b'fixture'))
    cfg=json.loads(files['manifest.json'])
    assert cfg['host_permissions']==['https://publisher.tld/*']
    assert 'key' not in cfg and cfg['version']==VERSION
    if len(sys.argv)>1:
        # A private kit must never be accepted as the public signed build.
        denied(check_files,Path(sys.argv[1]).resolve(),sample)
    with sync_playwright() as pw:
        browser=pw.chromium.launch()
        try:
            tab=browser.new_page()
            requests=[]
            tab.on('request',lambda req:requests.append(req.url))
            for source_html in (preview,final):
                tab.set_content(source_html)
                assert tab.locator('h1').count()==1 and tab.locator('h2').count()>=5
                assert tab.locator('table tbody tr').count()>=8
                assert tab.locator('a[href^="https://"]').count()>=3
                for width in (320,390,1366):
                    tab.set_viewport_size(dict(width=width,height=760))
                    assert tab.evaluate("document.documentElement.scrollWidth<=innerWidth")
            assert not requests
        finally:browser.close()
    print('PASS release metadata, unsigned/private rejection, Chrome permission scope, escaped disclosures, offline policy at 320/390/1366px')

if __name__=='__main__':
    run()
