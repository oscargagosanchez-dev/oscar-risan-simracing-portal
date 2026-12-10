// Local audio only. RMS over 20ms frames, smoothed intensity and voiced-time windows.
// Calibration uses robust percentiles of normal voiced frames, not a single maximum.
class RisanV4 extends AudioWorkletProcessor {
 constructor(){
 super();this.threshold=78;this.profile=null;this.cal=false;this.frames=[];this.elapsed=0;this.ss=0;this.n=0;this.peak=0;this.post=0;this.recent=[];this.lastStrong=-1e9;this.lastModerate=-1e9;this.clock=0;this.smoothed=0;this.maxScore=0;this.maxDb=-120;this.maxHot=0;this.totalFrames=0;this.aboveFrames=0;this.strongArmed=true;this.quietMs=0;
 this.port.onmessage=({data:d})=>{
 if(d.type==='config'){this.threshold=Number(d.threshold)||78;this.profile=d.profile||null;}
 if(d.type==='resetStats'){this.maxScore=0;this.maxDb=-120;this.maxHot=0;this.totalFrames=0;this.aboveFrames=0;this.recent=[];this.strongArmed=true;this.quietMs=0;this.smoothed=0;this.lastStrong=-1e9;this.lastModerate=-1e9;}
 if(d.type==='calibrate'){this.cal=true;this.frames=[];this.elapsed=0;this.recent=[];this.smoothed=0;}
 };
 }
 process(inputs){
 const ch=inputs[0]?.[0];if(!ch)return true;
 for(const v of ch){this.ss+=v*v;this.n++;this.peak=Math.max(this.peak,Math.abs(v));}
 if(this.n<sampleRate*.02)return true;
 const rms=Math.sqrt(this.ss/this.n),peak=this.peak,dt=this.n/sampleRate*1000;
 this.ss=0;this.n=0;this.peak=0;this.clock+=dt;this.post+=dt;
 const db=20*Math.log10(Math.max(rms,1e-6));
 if(this.cal){
 this.elapsed+=dt;this.frames.push(db);
 if(this.post>=100){this.port.postMessage({type:'level',db,score:0,peak});this.port.postMessage({type:'calProgress',pct:Math.min(100,this.elapsed/12000*100)});this.post=0;}
 if(this.elapsed>=12000){
 const voiced=this.frames.filter(v=>v>-50).sort((a,b)=>a-b);
 this.cal=false;
 if(voiced.length<75){this.port.postMessage({type:'calError',message:'No se detectó suficiente voz. Comprueba el micro y habla durante la calibración.'});return true;}
 const q=p=>voiced[Math.min(voiced.length-1,Math.floor(p*(voiced.length-1)))];
 this.profile={v:4,p50:q(.5),p85:q(.85),p95:q(.95)};
 this.port.postMessage({type:'calDone',profile:this.profile});
 }
 return true;
 }
 let score=0;
 if(this.profile?.v===4){
 const p=this.profile,ref=Math.max(p.p85,p.p50+2);
 // Normal speech at reference is approximately 25 points; +6dB ~70.
 const voiced=db>Math.max(-55,p.p50-12);
 const raw=voiced?Math.max(0,Math.min(100,25+(db-ref)*9.0)):0;
 this.smoothed=raw > this.smoothed ? .45*this.smoothed+.55*raw : .75*this.smoothed+.25*raw;
 score=Math.round(this.smoothed);
 this.recent.push({at:this.clock,score,dt,voiced});this.recent=this.recent.filter(x=>this.clock-x.at<=900);
 const hot=t=>this.recent.filter(x=>x.voiced&&x.score>=t).reduce((a,x)=>a+x.dt,0);
 const mod=Math.max(45,this.threshold-24);
 if(hot(mod)>=220&&this.clock-this.lastModerate>=1000){this.lastModerate=this.clock;this.port.postMessage({type:'moderate',score:Math.max(...this.recent.map(x=>x.score)),duration_ms:Math.round(hot(mod))});}
 const strongMs=hot(this.threshold);this.maxScore=Math.max(this.maxScore,score);this.maxDb=Math.max(this.maxDb,db);this.maxHot=Math.max(this.maxHot,strongMs);this.totalFrames++;if(voiced&&score>=this.threshold)this.aboveFrames++;
 if(score<Math.max(30,this.threshold-25)){this.quietMs+=dt;if(this.quietMs>=700)this.strongArmed=true;}else this.quietMs=0;
 if(this.strongArmed&&strongMs>=250&&this.clock-this.lastStrong>=1800){this.lastStrong=this.clock;this.strongArmed=false;this.quietMs=0;this.port.postMessage({type:'trigger',score:Math.max(...this.recent.map(x=>x.score)),duration_ms:Math.round(strongMs),db});}
 }
 if(this.post>=100){this.port.postMessage({type:'level',db,score,peak,stats:{max_score:this.maxScore,max_dbfs:this.maxDb,max_hot_ms:Math.round(this.maxHot),frames:this.totalFrames,above_frames:this.aboveFrames}});this.post=0;}
 return true;
 }
}
registerProcessor('risan-v4',RisanV4);
