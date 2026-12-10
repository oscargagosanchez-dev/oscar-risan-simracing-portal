const fs=require('fs'),vm=require('vm'),assert=require('assert');
let Processor;
const ctx={sampleRate:48000,AudioWorkletProcessor:class{constructor(){this.messages=[];this.port={postMessage:d=>this.messages.push(d)};}},registerProcessor:(name,p)=>Processor=p};
vm.createContext(ctx);vm.runInContext(fs.readFileSync(__dirname+'/src/voice.js','utf8'),ctx);
function trial(db,ms){const p=new Processor();p.port.onmessage({data:{type:'config',threshold:70,profile:{v:4,p50:-30,p85:-24,p95:-21}}});const feed=(d,t)=>{const a=new Float32Array(960).fill(10**(d/20));for(let i=0;i<t/20;i++)p.process([[a]]);};feed(-24,1000);feed(db,ms);feed(-60,1000);return p.messages;}
assert(!trial(-24,1000).some(m=>m.type==='trigger'),'normal voice');
assert(!trial(-8,40).some(m=>m.type==='trigger'),'isolated spike');
assert(trial(-15,340).some(m=>m.type==='trigger'),'sustained reaction');
assert(trial(-15,340).some(m=>m.stats?.max_hot_ms>=250),'diagnostics');
console.log('Voice synthetic tests OK');