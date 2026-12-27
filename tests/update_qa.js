// Simulate hosted build downloads without loading or contacting a provider.
const assert=require('node:assert/strict');
const {readFileSync}=require('node:fs');
const {createHash,webcrypto}=require('node:crypto');
const path=require('node:path');
const vm=require('node:vm');
const worker=readFileSync(path.join(__dirname,'../extension/background.js'),'utf8').replace(/^import .*;$/gm,'');
const file=Buffer.from('MZ synthetic installer, no executable content here.');
const sha=bytes=>createHash('sha256').update(bytes).digest('hex');
const source='https://releases.example.test/v0.2.0/Account-Switch-Setup.exe';
function event(){
    const all=new Set();
    return {addListener:fn=>all.add(fn),removeListener:fn=>all.delete(fn),emit:payload=>all.forEach(fn=>fn(payload)),size:()=>all.size};
}
function test({installer=source,digest=sha(file),body=file,permission=true,state='complete',saved,deny=false}={}){
    const results={fetches:0,download:[],saved,notifications:[]};
    const chrome={
        runtime:{onMessage:event(),onStartup:event(),onInstalled:event()},
        alarms:{onAlarm:event()},
        permissions:{contains:async()=>permission},
        storage:{local:{get:async()=>({verifiedConnector:results.saved}),set:async x=>results.saved=x.verifiedConnector}},
        downloads:{
            onChanged:event(),onErased:event(),
            download:async opts=>{results.download.push(opts);return 117;},
            search:async ({id})=>{
                assert.equal(id,117);
                if(state==='progress')setTimeout(()=>chrome.downloads.onChanged.emit({id:117,state:{current:'complete'}}),15);
                return [{state}];
            }
        },
        notifications:{create:async(id,obj)=>results.notifications.push({id,obj})}
    };
    const context=vm.createContext({chrome,URL,crypto:webcrypto,installer,installerSha256:digest,
        expectedConnector:'0.2.0',btoa,clearTimeout,setTimeout,fetch:async(url,opts)=>{
            results.fetches++;
            assert.equal(url,source);
            assert.equal(opts.redirect,'error');
            assert.equal(opts.credentials,'omit');
            assert.equal(opts.referrerPolicy,'no-referrer');
            if(deny)throw Error('Simulated connection failure');
            return new Response(body);
        }});
    vm.runInContext(worker,context);
    return {queue:context.queueUpdate,results,chrome};
}
(async()=>{
    const sample=test({state:'progress'});
    await Promise.all([sample.queue(),sample.queue(),sample.queue()]);
    const {results,chrome}=sample;
    assert.equal(results.saved,sha(file));
    assert.equal(results.download.length,1);
    assert.equal(results.notifications.length,1);
    assert.equal(results.fetches,1);
    const {url,saveAs,filename}=results.download[0];
    assert.ok(url.startsWith('data:application/octet-stream;base64,'));
    assert.deepEqual(Buffer.from(url.split(',')[1],'base64'),file);
    assert.equal(filename,'Account-Switch-Setup.exe');assert.equal(saveAs,false);
    assert.equal(chrome.downloads.onChanged.size(),0);
    assert.equal(chrome.downloads.onErased.size(),0);
    await sample.queue();assert.equal(results.fetches,1);
    const previous=test({saved:sha(file)});await previous.queue();
    assert.equal(previous.results.fetches,0);
    await previous.queue(true);assert.equal(previous.results.download[0].saveAs,true);
    for(const options of [{installer:''},{installer:source.replace('https:','http:')},{permission:false},
          {digest:''},{installer:source+'?bad=1'},{installer:source+'#unsafe'},
          {body:Buffer.from('MZ different installer')},{deny:true},
          {body:Buffer.from('opaque'),digest:sha('opaque')},
          {body:Buffer.alloc(16*1024*1024+1)}]){
        const fail=test(options);await assert.rejects(()=>fail.queue());
        assert.equal(fail.results.saved,undefined);assert.equal(fail.results.download.length,0);
    }
    const canceled=test({state:'interrupted'});await assert.rejects(()=>canceled.queue());
    assert.equal(canceled.results.saved,undefined);assert.equal(canceled.results.notifications.length,0);
    console.log('PASS offline update consent, pinned bytes, size, redirects, deduplication, interruption and completion');
})().catch(err=>{console.error(err);process.exitCode=1;});
