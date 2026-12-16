const fs=require('fs'),vm=require('vm'),assert=require('assert');
const h=fs.readFileSync(__dirname+'/src/index.html','utf8');
const src=h.slice(h.indexOf('const TWITCH_CLIENT='),h.indexOf('function directDecision('));
const helpers=h.slice(h.indexOf('function recoverableClipRows('),h.indexOf('// Pure policy'));
const elements=new Proxy({}, {get:(o,k)=>o[k]??(o[k]={checked:false,disabled:false,value:'30',textContent:''})});
const records=[],calls=[],archive=[],pending=new Map();let seq=0,armed=true,sessionId='session-A',mode='smart',hold=true,holdDelay=false;
let delayResolvers=[];
const response=data=>({ok:true,json:async()=>({data})});
const context={delayMs:()=>5000,renderHistory:()=>{},refreshSessions:async()=>{},E:id=>elements[id],sessionStorage:{getItem:()=>null,setItem(){},removeItem(){}},
 record:(result,reason,extra={})=>records.push({key:'new'+(++seq),time:new Date().toISOString(),session_id:sessionId,mode,result,reason,...extra}),
 archiveStore:{all:async()=>archive},history:records,
 performance:{now:()=>0},Date,URL,URLSearchParams,AbortSignal,starting:false,get armed(){return armed;},get sessionId(){return sessionId;},get mode(){return mode;},
 fetch:async(url,opt)=>{calls.push({url,opt});if(url.includes('/streams?'))return response([{id:'live'}]);if(opt.method==='POST')return response([{id:'clip'+calls.filter(c=>c.opt.method==='POST').length}]);const id=new URL(url).searchParams.get('id');if(hold)return new Promise(r=>pending.set(id,r));return response([{id,broadcaster_id:'123',duration:30,url:'https://clips.twitch.tv/'+id}]);},
 setTimeout:f=>holdDelay?delayResolvers.push(f):f()
};
vm.createContext(context);vm.runInContext(helpers+'\n'+src,context);
const run=x=>vm.runInContext(x,context);const posts=()=>calls.filter(c=>c.opt.method==='POST').length;
async function until(f){for(let i=0;i<100&&!f();i++)await new Promise(r=>setImmediate(r));assert(f(),'timed out');}
(async()=>{
 run("twitchToken='fake';twitchUser={id:'123',login:'test'};lastValidated=Date.now();realArmed=true");
 const a=run("createRealClip('voice',{voice:99})");
 await until(()=>pending.has('clip1'));assert.equal(run('twitchBusy'),0,'confirmation must not block submission');
 const b=run("createRealClip('incident',{event:'INCIDENT_MEDIUM',decision_rank:75})");
 await until(()=>pending.has('clip2'));assert.equal(posts(),2,'second POST must occur while first GET pending');
 armed=false;run('disarmReal()');sessionId='session-B';mode='telemetry';
 for(const [id,resolve] of pending)resolve(response([{id,broadcaster_id:'123',duration:30,url:'https://clips.twitch.tv/'+id}]));
 await Promise.all([a,b]);
 assert.equal(records.filter(x=>x.result==='CLIP CREADO').length,2);
 assert(records.filter(x=>x.result==='CLIP CREADO').every(x=>x.session_id==='session-A'&&x.mode==='smart'),'original session must remain attributed');
 // A cancelled pre-POST delay never creates a clip.
 armed=true;run('realArmed=true');holdDelay=true;
 const c=run("createRealClip('cancelled',{event:'INCIDENT_HIGH',decision_rank:100})");
 await until(()=>delayResolvers.length>0);armed=false;run('disarmReal()');holdDelay=false;delayResolvers.splice(0).forEach(f=>f());await c;assert.equal(posts(),2);
 assert(records.some(x=>x.result==='Clip cancelado'));
 // Recovery finds a previously unconfirmed ID, never issues POST, preserves session, deduplicates.
 hold=false;archive.push({key:'old1',session_id:'old-session',mode:'smart',time:'2026-12-16T18:00:00Z',result:'Clip solicitado',reason:'old',clip_id:'recover-me'},{key:'old2',session_id:'old-session',mode:'smart',time:'2026-12-16T18:01:00Z',result:'Clip sin confirmar',reason:'old',clip_id:'recover-me'});
 await run('recoverClips()');assert.equal(posts(),2);assert(records.some(x=>x.clip_id==='recover-me'&&x.result==='CLIP CREADO'&&x.session_id==='old-session'&&x.recovered));
 await run('recoverClips()');assert.equal(records.filter(x=>x.clip_id==='recover-me'&&x.result==='CLIP CREADO').length,1);
 // A failed POST is never retried by recovery (no ID).
 archive.push({key:'old3',session_id:'old-session',mode:'smart',time:'2026-12-16T18:02:00Z',result:'Error Twitch',reason:'timeout'});
 await run('recoverClips()');assert.equal(posts(),2);
 // Stronger contextual gate is optional, not applied to sports or voice-only.
 const gate=run('smartVoiceGate'),raw=Array.from({length:26},(_,i)=>({at:500+i*100,db:i<8?-20:-60}));
 assert(gate({score:98,db:-14},raw,4000,{p50:-30},65,false).accepted);
 assert(!gate({score:98,db:-14},raw,4000,{p50:-30},65,true).accepted);
 assert(gate({score:98,db:-10},raw,4000,{p50:-30},65,true).accepted);
 console.log('RC5 parallel confirmation, cancellation, recovery, original session, voice option: OK');
})().catch(e=>{console.error(e);process.exitCode=1;});
