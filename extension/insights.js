// Quotas are percentages of separate limits, never transferable balances.
const quotaWindows = {five:'resetFive', weekly:'resetWeekly', thirty:'resetThirty'};
const periods = Object.keys(quotaWindows);
const validPct = n => Number.isFinite(n) && n >= 0 && n <= 100;
const availableKeys = a => periods.filter(key => validPct(a?.usage?.[key]));
const snapshotQuality = a => Math.min(...availableKeys(a).map(key => a.usage[key]));

// The live subscription and the last sign-in snapshot can disagree. Use the
// former only within the billing cache window, including an explicit null end
// date for a free plan. A known inactive account always needs a manual choice.
export function freshSubscription(checkedAt,now=Date.now()) {
    const age=now-Date.parse(checkedAt);
    return Number.isFinite(age)&&age>=-60000&&age<=15*60*1000;
}

export function health(a, now = Date.now()) {
    if (!a) return 'unknown';
    // A healthy quota in a mismatched profile does not establish whose login
    // would be activated. Exclude it from smart and one-click switching.
    if (a.subscriptionError==='mismatch')return 'error';
    const record=a.provider==='codex'&&a.subscription;
    if(record?.active===false)return 'billingInactive';
    const fresh=record?.active===true&&!a.subscriptionError&&freshSubscription(record.checkedAt,now);
    const expiry = fresh?record.validUntil:a.usage?.validUntil === undefined ? a.validUntil : a.usage.validUntil;
    if (expiry && Date.parse(expiry) <= now) return 'expired';
    if (a.error) return 'error';
    const keys = availableKeys(a);
    if (!keys.length) return 'unknown';
    const age = now - Date.parse(a.updatedAt);
    if (!Number.isFinite(age) || age < -60000 || age > 15*60000 ||
        keys.some(key => Date.parse(a.usage[quotaWindows[key]]) <= now)) return 'stale';
    return snapshotQuality(a) === 0 ? 'exhausted' : 'ready';
}

export function visibleHealth(a,privateMode) {
    const result=health(a);
    return privateMode&&['expired','billingInactive','error'].includes(result)?'review':result;
}

export function rankAccounts(accounts, now = Date.now()) {
    // Maximize the bottleneck first. Prefer the shorter window on ties.
    return accounts.filter(a=>a.provider==='codex' && !a.active && health(a,now)==='ready')
        .sort((a,b)=>snapshotQuality(b)-snapshotQuality(a) ||
            (b.usage.five??-1)-(a.usage.five??-1) ||
            (b.usage.weekly??-1)-(a.usage.weekly??-1) ||
            Number(!!b.pinned)-Number(!!a.pinned) || String(a.id).localeCompare(String(b.id)));
}

export function aggregate(accounts, now = Date.now()) {
    const valid = accounts.filter(a=>a.provider==='codex' && ['ready','exhausted'].includes(health(a,now)));
    return Object.fromEntries(periods.map(key=>{
        const rows = valid.map(a=>a.usage[key]).filter(validPct);
        return [key,{count:rows.length,average:rows.length ? Math.round(rows.reduce((v,n)=>v+n,0)/rows.length*10)/10 : null}];
    }));
}

export function forecast(samples, account, key, now = Date.now()) {
    if (!periods.includes(key) || !Array.isArray(samples) || health(account,now)!=='ready') return null;
    const remaining = account.usage[key];
    if (!validPct(remaining) || remaining<=0) return null;
    const resetKey = quotaWindows[key], reset = Date.parse(account.usage[resetKey]);
    // Require a known reset. Never extrapolate through a recharge or a new allowance window.
    if (!Number.isFinite(reset) || reset <= now) return null;
    const since = now - ({five:5,weekly:168,thirty:720})[key]*3600000;
    const rows = samples.filter(p=>p.id===account.id && validPct(p[key]) && Date.parse(p.at)>=since && Date.parse(p.at)<=now)
        .sort((a,b)=>Date.parse(b.at)-Date.parse(a.at));
    const usable = [];
    for (const row of rows) {
        const prev=usable.at(-1), time=Date.parse(row.at);
        if (Date.parse(row[resetKey])!==reset || row[key] < (prev?.value??remaining)) break;
        if (prev?.time===time) continue;
        usable.push({time,value:row[key]});
    }
    if (usable.length<3) return null;
    const start=usable.at(-1), end=usable[0];
    if (end.value!==remaining || now-end.time>15*60000 || end.time-start.time<15*60000 || start.value-end.value<2) return null;
    const rate=(start.value-end.value)/((end.time-start.time)/3600000);
    const hours=remaining/rate, at=end.time+hours*3600000;
    if (at<=now || at>=reset) return null;
    return {rate, hours:(at-now)/3600000, at:new Date(at).toISOString()};
}
