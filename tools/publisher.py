"""Prepare private previews or verify a signed production bundle. Nothing is uploaded."""
import argparse
import html
import json
import re
import subprocess
from pathlib import Path
from urllib.parse import urlsplit
from zipfile import ZipFile
from package import ROOT, EXE, DEV_ID, VERSION, extension, source, sha, verify_signature, archive

TEMPLATE=ROOT/'store/publisher.template.json'

def require(condition,message):
    if not condition:
        raise ValueError(message)

def public_url(url):
    # Require simple HTTPS origins. Do not perform DNS or HTTP calls.
    u=urlsplit(url)
    host=u.hostname or ''
    require(url.isascii() and u.scheme=='https' and host==u.netloc and
            url.startswith('https://'+host) and len(host)<254 and
            re.fullmatch(r'(?:[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?\.)+[a-z]{2,63}',host)
            and not host.endswith(('.local','.localhost','.invalid','.test','.example','.internal'))
            and '.'.join(host.split('.')[-2:]) not in {'example.com','example.org','example.net'}
            and re.fullmatch(r'[A-Za-z0-9/_.~-]*',u.path) and '..' not in u.path.split('/')
            and not u.query and not u.fragment and '?' not in url and '#' not in url,
            'Supply a public HTTPS address without credentials, query, fragments or ports.')
    return host

def metadata(info):
    expected=json.loads(TEMPLATE.read_text('utf8'))
    require(isinstance(info,dict) and set(info)==set(expected),'Use the publisher.template.json fields.')
    for field,value in info.items():
        require(isinstance(value,str) and value.strip()==value and 0<len(value)<=1000 and value.isprintable(),
                'Missing or invalid publisher field '+field)
    for field in ('support_url','privacy_url','host_privacy_url','setup_url'):
        public_url(info[field])
    require(info['privacy_url']!=info['setup_url'] and info['support_url']!=info['setup_url'],
            'Separate the installer URL from the published support and privacy pages.')
    require(info['setup_url'].endswith('/'+EXE),'Choose a direct Windows installer URL.')
    addr=info['support_email']
    require(re.fullmatch(r'[A-Za-z0-9._+-]+@[a-z0-9.-]+',addr),'Supply the publisher support email.')
    public_url('https://'+addr.rsplit('@',1)[1])
    require(re.fullmatch('[a-p]{32}',info['store_id']) and info['store_id']!=DEV_ID,
            'The production build needs the assigned Chrome Web Store item ID.')
    require(re.fullmatch('[a-fA-F0-9]{40}',info['signer_thumbprint']),'Supply the signer thumbprint.')
    return info

def page(info=None):
    # Render only the project's small, trusted Markdown subset. Escape all
    # publisher-supplied values separately, including the hosting disclosure.
    esc=html.escape
    def inline(line):
        line=esc(line)
        line=re.sub(r'\[([^\]]+)\]\((https://[a-z0-9./_-]+)\)',r'<a href="\2">\1</a>',line)
        line=re.sub(r'\*\*(.+?)\*\*',r'<strong>\1</strong>',line)
        mark=chr(96)
        return re.sub(mark+'([^'+mark+']+)'+mark,r'<code>\1</code>',line)
    def anchor(url,label):
        return '<a href="'+esc(url,quote=True)+'">'+esc(label)+'</a>'
    blocks=[]
    table=False
    listing=False
    def finish():
        nonlocal table,listing
        if table:blocks.append('</tbody></table>');table=False
        if listing:blocks.append('</ul>');listing=False
    lines=(ROOT/'store/PRIVACY.md').read_text('utf8').splitlines()
    for line in lines:
        if not line:
            finish()
        elif line.startswith('# '):
            blocks.append('<h1>'+inline(line[2:])+'</h1>')
        elif line.startswith('This notice covers'):
            if not info:
                blocks.append('<aside>Private preview · Publisher contact and download host still required.</aside>')
            else:
                blocks.append('<p>'+esc(info['publisher'])+' · Chrome extension and Windows connector '+VERSION+'</p>')
                blocks.append('<p>Downloads are served by '+anchor(info['host_privacy_url'],info['hosting_provider'])+
                              ' at '+esc(urlsplit(info['setup_url']).hostname)+'. '+esc(info['host_data_handling'])+'</p>')
        elif line.startswith('For this GitHub release'):
            if not info:blocks.append('<p>'+inline(line)+'</p>')
            else:blocks.append('<p>'+anchor(info['support_url'],'Support')+' · '+
                anchor('mailto:'+info['support_email'],info['support_email'])+
                '</p><p>Keep login files, passwords, tokens, backup passphrases, PINs and private screenshots out of support requests.</p>')
        elif line.startswith('- The GitHub edition of Connect Codex'):
            finish()
            if info:
                blocks.append('<p>Downloads use the fixed publisher URL. Optional verified downloads require permission. Windows setup is always manual.</p>')
            else:
                blocks.append('<p>Private local downloads use a temporary loopback helper.</p>')
        elif line.startswith('## '):
            finish()
            blocks.append('<h2>'+inline(line[3:])+'</h2>')
        elif line.startswith('|'):
            cells=[c.strip() for c in line[1:-1].split('|')]
            if cells[0]=='---':continue
            if not table:
                blocks.append('<table><thead><tr>'+''.join('<th>'+inline(c)+'</th>' for c in cells)+'</tr></thead><tbody>')
                table=True
            else:blocks.append('<tr>'+''.join('<td>'+inline(c)+'</td>' for c in cells)+'</tr>')
        elif line.startswith('- '):
            if not listing:blocks.append('<ul>');listing=True
            blocks.append('<li>'+inline(line[2:])+'</li>')
        else:blocks.append('<p>'+inline(line)+'</p>')
    finish()
    return ("""<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<meta name="referrer" content="no-referrer">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'">
<title>Privacy · Codex and Antigravity Account Switcher</title>
<style>
body{margin:0;background:#f4f7fd;font:16px/1.6 system-ui,sans-serif;color:#192742}
main{max-width:860px;margin:0 auto;background:white;padding:clamp(18px,6vw,68px);overflow-wrap:anywhere}
header{color:#224dc9;font-weight:700;letter-spacing:.1em;font-size:.88rem}
h1,h2{line-height:1.18;letter-spacing:-.035em}h1{font-size:clamp(2rem,6vw,3rem);margin:.5em 0}
h2{margin-top:2em}aside{padding:12px 16px;border-left:3px solid #935105;background:#fff3d6;color:#653900}
a{color:#163fb5;text-underline-offset:3px}td,th{padding:12px;vertical-align:top;text-align:left;border-bottom:1px solid #dce3f0}
th{background:#edf3ff}table{border-collapse:collapse;font-size:.94rem}li+li{margin-top:12px}ul{padding-left:1.2em}
code{font-size:.92em;background:#f1f4fa}td:first-child{width:30%;font-weight:600}
@media(max-width:540px){td,th{padding:8px}td:first-child{width:34%}}
</style></head><body><main><header>Codex and Antigravity Account Switcher</header>""" +
            '\n'.join(blocks)+'</main></body></html>\n').encode('utf8')

def check_files(folder,info):
    """Verify an explicitly selected publisher-signed installer before executing diagnostics."""
    info=metadata(info)
    app=folder/EXE
    store=folder/'Account-Switch-Store.zip'
    require(app.is_file() and store.is_file(),'Build the store pair in a clean output folder first.')
    verify_signature(app,info['signer_thumbprint'])
    raw=app.read_bytes()
    digest=sha(raw)
    require((folder/(EXE+'.sha256')).read_text('ascii').strip()==digest+'  '+EXE,'Installer digest mismatch.')
    expected=extension(source(),info['setup_url'],store=True,digest=digest)
    with ZipFile(store) as z:
        require(len(z.namelist())==len(expected) and set(z.namelist())==set(expected),'Unexpected Chrome package files.')
        for path,data in expected.items():
            require(z.getinfo(path).file_size==len(data) and z.read(path)==data,'Mismatched Chrome file '+path)
    diag=json.loads(subprocess.check_output([str(app.resolve()),'--check'],timeout=20))
    require(diag['extension']==info['store_id'] and diag['version']==VERSION and
            diag['host']=='com.accountswitch.connector','Installer pairing mismatch.')
    require(sha(app.read_bytes())==digest,'Installer changed while checking.')
    return digest

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--preview',type=Path,help='Write a local privacy preview with a draft warning.')
    parser.add_argument('--config',type=Path)
    parser.add_argument('--folder',type=Path,help='Signed release folder from package.py.')
    args=parser.parse_args()
    if args.preview:
        require(not args.config and not args.folder and args.preview.suffix.lower()=='.html','Use --preview alone with an HTML destination.')
        args.preview.parent.mkdir(parents=True,exist_ok=True)
        args.preview.write_bytes(page())
        print('Local privacy preview created. Publisher details are still required.')
        return
    require(args.config and args.folder,'Supply --config and --folder for a signed release.')
    info=metadata(json.loads(args.config.read_text('utf-8-sig')))
    digest=check_files(args.folder,info)
    site=page(info)
    require(b'Private preview' not in site and b'Limited Use' in site,'Review the privacy page template.')
    (args.folder/'privacy.html').write_bytes(site)
    details={'version':VERSION,'itemId':info['store_id'],'setupSha256':digest,'setupUrl':info['setup_url'],
        'storeZipSha256':sha((args.folder/'Account-Switch-Store.zip').read_bytes()),
        'privacyUrl':info['privacy_url'],'privacySha256':sha(site),
        'status':'Local files verified. Verify hosted downloads, legal disclosures and the store installation before submitting.'}
    (args.folder/'release-check.json').write_text(json.dumps(details,indent=2)+'\n','utf8')
    archive(args.folder/'Account-Switch-Hosting.zip',{EXE:(args.folder/EXE).read_bytes(),
        EXE+'.sha256':(args.folder/(EXE+'.sha256')).read_bytes(),'privacy.html':site})
    print(details['status'])

if __name__=='__main__':
    try:main()
    except (ValueError,OSError,KeyError,subprocess.SubprocessError) as err:raise SystemExit(str(err))
