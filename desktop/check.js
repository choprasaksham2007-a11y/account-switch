// Only served to a hidden self-test backed by an empty temporary store or demo.
async function check() {
    const demo = location.search.includes('demo=1');
    const api = globalThis.accountSwitchDesktop;
    if(!api) return false;
    const result = await api.sendMessage({op:'status'});
    if (demo ? result.ok : !(result.ok && result.state?.security?.encrypted && result.state.accounts.length===0 && !result.state.settings.monitor)) return false;
    for(let tryNo=0;tryNo<100;tryNo++){
        const app=document.querySelector('#app');
        if(app && app.getAttribute('aria-busy')!=='true' && app.querySelector('button') && document.styleSheets.length){
            await document.fonts.ready;
            if(!demo) return !app.querySelector('.profile') && !app.querySelector('.welcome');
            const account=app.querySelector('.profile:not(.active) .quick');
            if(!account || !app.querySelector('.hero .five time'))return false;
            account.click();
            return document.querySelectorAll('dialog[open] input[type=checkbox]').length===1 &&
                !!document.querySelector('dialog[open] .force input:not(:checked)');
        }
        await new Promise(resolve=>setTimeout(resolve,70));
    }
    return false;
}
check().then(test=>chrome.webview.postMessage({test:!!test})).catch(()=>chrome.webview.postMessage({test:false}));