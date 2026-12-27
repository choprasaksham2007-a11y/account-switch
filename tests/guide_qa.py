"""Check the local start page, links, offline policy, and checksum list."""
from pathlib import Path
from playwright.sync_api import sync_playwright
import hashlib, sys

directory=Path(sys.argv[1]).resolve()
checklist=(directory/'SHA256SUMS.txt').read_text('ascii').splitlines()
assert len(checklist)==10
for row in checklist:
    digest,name=row.split('  ',1)
    assert Path(name).name==name and hashlib.sha256((directory/name).read_bytes()).hexdigest()==digest

with sync_playwright() as pw:
    browser=pw.chromium.launch()
    try:
        page=browser.new_page()
        requests=[]
        page.on('request',lambda req:requests.append(req.url))
        page.goto((directory/'Start.html').as_uri())
        paths=page.locator('a').evaluate_all('xs=>xs.map(x=>x.getAttribute("href"))')
        assert len(paths)==9
        for href in paths:
            assert href=='#files' or ((directory/href).is_file() and Path(href).name==href)
        assert len(page.locator('img').all())==2
        assert page.locator('img').evaluate_all("xs=>xs.every(x=>x.complete&&x.naturalWidth>0)")
        page.locator('summary').click()
        assert page.locator('dd').first.inner_text().strip()==(directory/'Account-Switch-Setup.exe.sha256').read_text('ascii').split()[0]
        for width in (320,398,768,1024,1280):
            page.set_viewport_size({'width':width,'height':960})
            assert page.evaluate("document.documentElement.scrollWidth<=innerWidth"),width
            if len(sys.argv)>2 and width in (398,1280):
                out=Path(sys.argv[2])
                out.mkdir(parents=True,exist_ok=True)
                page.screenshot(path=str(out/f'guide-{width}.png'),full_page=True)
        page.locator('a[href="Privacy-Preview.html"]').click()
        assert 'Private preview' in page.locator('aside').inner_text()
        page.go_back()
        page.locator('a[href="Account-Switch-Demo.html"]').click()
        page.locator('.profile.active').first.wait_for()
        assert not [r for r in requests if not r.startswith(('file:','data:','blob:'))]
        print("PASS local guide links, offline demo, policy preview, installer fingerprint, 10 checksums and 320 to 1280 px layouts")
    finally:browser.close()
