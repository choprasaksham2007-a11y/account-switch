"""Generate a local, self-contained release handoff. Never contacts external services."""
import argparse
import base64
import hashlib
import json
from pathlib import Path
from zipfile import ZipFile
from publisher import page, require
from package import ROOT, VERSION, EXE, DEV_ID

def digest(data):
    return hashlib.sha256(data).hexdigest()

def build(folder):
    folder=folder.resolve()
    chrome_name='Account-Switch-Chrome.zip'
    kit_name='Account-Switch-Windows.zip'
    data=(folder/EXE).read_bytes()
    sha=digest(data)
    require(sha==(folder/(EXE+'.sha256')).read_text('ascii').split()[0],'Setup checksum mismatch.')
    with ZipFile(folder/chrome_name) as ext, ZipFile(folder/kit_name) as kit:
        cfg=json.loads(ext.read('manifest.json'))
        require('key' in cfg and cfg['version']==VERSION,'Choose a private build.')
        require(kit.read(EXE)==data and sha.encode() in ext.read('release.js'),'Choose a matching Windows kit.')
        require(all(ext.read(p)==kit.read('extension/'+p) for p in ext.namelist()),'Chrome files do not match.')
        icon=base64.b64encode(ext.read('icons/128.png')).decode()
        font='data:font/woff2;base64,'+base64.b64encode(ext.read('fonts/dm-sans.woff2')).decode()
        license_text=ext.read('fonts/OFL.txt').decode('utf8').replace('--','- -')
        scene='data:image/jpeg;base64,'+base64.b64encode(ext.read('assets/grove.jpg')).decode()
    photo=base64.b64encode((ROOT/'docs/Dashboard.png').read_bytes()).decode()
    directory={
        'Account-Switch-Demo.html':'Try the offline demo',
        kit_name:'Windows kit',
        chrome_name:'Chrome extension only',
        'Account-Switch-Source.zip':'Source and tests',
        'Account-Switch-Store-Kit.zip':'Listing and artwork',
        'Account-Switch-Store-DRAFT.zip':'Web Store draft',
        'Privacy-Preview.html':'Privacy preview'
    }
    (folder/'Privacy-Preview.html').write_bytes(page())
    guide=ROOT/'store/guide.html'
    def a(p):
        require((folder/p).is_file(),p+' missing.')
        size=(folder/p).stat().st_size
        return '<a href="'+p+'"><span>'+directory[p]+'</span><small>'+(
            f'{size/1e6:.2f} MB' if size>=1e6 else f'{size/1e3:.0f} KB')+' &nbsp; ↗</small></a>'
    parts=guide.read_text('utf8').replace('@@VERSION@@',VERSION).replace('@@ICON@@',icon).replace('@@DASH@@',photo)
    parts=parts.replace('@@FONT@@',font).replace('@@SCENE@@',scene)
    parts=parts.replace('</head>','<!-- '+license_text+' -->\n</head>')
    parts=parts.replace('@@HASH@@',sha).replace('@@ID@@',DEV_ID)
    parts=parts.replace('@@LOCAL@@',''.join(a(k) for k in list(directory)[1:4]))
    parts=parts.replace('@@PUBLISHER@@',''.join(a(k) for k in list(directory)[4:]))
    require('@@' not in parts,'Unresolved guide placeholder.')
    (folder/'Start.html').write_bytes(parts.encode('utf8'))
    entries=sorted([EXE,EXE+'.sha256','Start.html',*directory])
    checks=''.join(digest((folder/p).read_bytes())+'  '+p+'\n' for p in entries)
    (folder/'SHA256SUMS.txt').write_bytes(checks.encode('ascii'))
    print('Prepared Start.html, Privacy-Preview.html and checksums for',len(entries),'files.')

if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('folder',type=Path)
    build(parser.parse_args().folder)
