// Sahte sayaç hizmeti: sayac.js <soket> <emir kaydı>. Gerçeği testler/hizmet.sh'de sınanır.
const n=require("net"),fs=require("fs");const [,,yol,kayit]=process.argv;try{fs.unlinkSync(yol)}catch{}
const bas=Date.now();let kural={};const hiz={"org.mozilla.firefox":[6.2e6,1.4e5],"com.spotify.Client":[3.2e5,9e3],"discord":[4.1e4,3.8e4],"steam":[0,0],"/tailscaled":[1.2e4,8e3]},ilk={"org.mozilla.firefox":[2.1e9,1.8e8],"com.spotify.Client":[2.2e8,4e6],"discord":[9.1e7,6e7],"steam":[1.4e10,2e7],"/tailscaled":[3e6,2e6]};
const top=()=>{const s=(Date.now()-bas)/1000,o={};for(const a in hiz){const k=kural[a];o[a]=[0,1].map(i=>Math.round(ilk[a][i]+s*(k?.durdur?0:Math.min(hiz[a][i],k&&[k.inen,k.cikan][i]?[k.inen,k.cikan][i]*1000:1e12))))}return o};
const say=o=>Object.values(o).reduce((a,b)=>[a[0]+b[0],a[1]+b[1]],[0,0]);
n.createServer(c=>{let b="";c.on("error",()=>{});c.on("data",d=>{b+=d;if(!b.endsWith("\n"))return;const i=JSON.parse(b);b="";let r={};const t=top();const gun=k=>new Date(Date.now()-k*864e5-new Date().getTimezoneOffset()*6e4).toISOString().slice(0,10);
if(i.k!="durum")fs.appendFileSync(kayit,JSON.stringify(i)+"\n");
if(i.k=="durum")r={surum:"1.0.0",programlar:t,genel:say(t),bugun:{...t,"/*":say(t)},gun:gun(0),kurallar:kural,uyari:""};
if(i.k=="kural"){if(i.durdur||i.inen||i.cikan)kural[i.a]={durdur:i.durdur,inen:i.inen,cikan:i.cikan};else delete kural[i.a]}
if(i.k=="gunler"){r={gunler:{[gun(0)]:{...t,"/*":say(t)}}};for(let k=1;k<18;k++){const f=.3+.7*Math.abs(Math.sin(k*2.3)),o={};for(const a in ilk)o[a]=ilk[a].map(x=>Math.round(x*f));r.gunler[gun(k)]={...o,"/*":say(o)}}}
c.write(JSON.stringify(r)+"\n")})}).listen(yol);
