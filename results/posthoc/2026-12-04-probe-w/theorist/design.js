// Design calculation of probe-theorist for PLAN.md (probe-w study). Synthetic series only:
// the probe of main.rs \`record\` (ported, as in beta-check/theorist/lin.js) and invented mock shapes.
// No dataset file is read. Run: node design.js > design.txt
function mulberry(a){return function(){a|=0;a=a+0x6D2B79F5|0;let t=Math.imul(a^a>>>15,1|a);t=t+Math.imul(t^t>>>7,61|t)^t;return((t^t>>>14)>>>0)/4294967296}}
function gauss(r){let u=0;while(u===0)u=r();return Math.sqrt(-2*Math.log(u))*Math.cos(2*Math.PI*r())}
const RHO=Math.exp(-1);
function ar1(n,sd,r){let e=sd*gauss(r);const o=[];for(let i=0;i<n;i++){o.push(e);e=RHO*e+sd*Math.sqrt(1-RHO*RHO)*gauss(r)}return o}
function growth(t,mu0,kappa,th){ // Eq. 3, bisection on the log-odds of u
  const rhs=(1+kappa)*mu0*(t-th)+(1+kappa)*Math.log(0.5)-kappa*Math.log(0.5);
  let lo=-60,hi=60;for(let k=0;k<52;k++){const z=(lo+hi)/2;const lu=-Math.log1p(Math.exp(-z)),l1u=-Math.log1p(Math.exp(z));
    if((1+kappa)*lu-kappa*l1u<rhs)lo=z;else hi=z}
  const z=(lo+hi)/2,u=1/(1+Math.exp(-z));return [u,(1+kappa)*(1-u)/(1+kappa-u)]}
// truth T0 of the beta-check study (L1 row of the primary ladder, second-run record, four decimals)
const ROWS=[85043,71170,62142],DEPTH=[0.3,0.7,0.4],SH={mu0:0.2996,kappa:0.0687,c:0.9771};
const T0N=[[18.6933,1545.0255,9.9968],[57.2064,2030.5179,10.3512],[504.0382,1919.5976,10.5894]];
const FX={F:76.87937116815307,Te:9.637668169384948,t0:0},TREF=0.5;
const HB=[22,18,16]; // 1 h bins i = 1..H of the fits (second-run record, band table)
const smooth=[0,1,2].map(r=>{const n=Math.ceil(ROWS[r]/300),s=[];for(let k=1;k<=n;k++)s.push(growth(k/12,SH.mu0,SH.kappa,T0N[r][2]));return s});
function synthProbe(r,sd,rnd){const n=Math.ceil(ROWS[r]/300),w=ar1(Math.ceil(ROWS[r]/3600),sd,rnd),pv=[];
  for(let k=1;k<=n;k++){const [u,phi]=smooth[r][k-1];pv.push((1-DEPTH[r]*u*phi)*(1+w[Math.ceil(k/12)-1]))}return pv}
// ---- statistic W
function hourly(pv,H){const m=[];for(let i=1;i<=H;i++){let s=0;for(let k=12*i+1;k<=12*i+12;k++)s+=Math.log(pv[k-1]);m.push(s/12)}return m}
function med(a){const b=[...a].sort((x,y)=>x-y),n=b.length;return n%2?b[(n-1)/2]:(b[n/2-1]+b[n/2])/2}
function quant(a,q){const b=[...a].sort((x,y)=>x-y),p=q*(b.length-1),i=Math.floor(p);return b[i]+(p-i)*((b[i+1]??b[i])-b[i])}
const CW=0.6744897501960817*Math.sqrt(6-8*RHO+2*RHO*RHO);
function W(pv,H){const m=hourly(pv,H),D=[];for(let i=1;i<m.length-1;i++)D.push(Math.abs(m[i+1]-2*m[i]+m[i-1]));return med(D)/CW}
// ---- statistics sigma_lin and K (20 midpoints per bin stand for the seconds of the bin)
const MP=20,ell=t=>Math.log(1+FX.Te/(t+FX.t0))/Math.log(1+FX.Te/(TREF+FX.t0));
function modelBins(th,H){const C=[];for(let i=1;i<=H;i++){let s=0;for(let k=0;k<MP;k++){const t=i+(k+0.5)/MP,[u,phi]=growth(t,th[0],th[1],th[5]);
  s+=FX.F+th[3]*ell(t)+th[4]*u*((1-th[2])+th[2]*phi)}C.push(s/MP)}return C}
function inv(A){const n=A.length,M=A.map((r,i)=>[...r,...r.map((_,j)=>+(i===j))]);for(let c=0;c<n;c++){let p=c;for(let r=c+1;r<n;r++)if(Math.abs(M[r][c])>Math.abs(M[p][c]))p=r;[M[c],M[p]]=[M[p],M[c]];const d=M[c][c];for(let j=0;j<2*n;j++)M[c][j]/=d;for(let r=0;r<n;r++)if(r!==c){const f=M[r][c];for(let j=0;j<2*n;j++)M[r][j]-=f*M[c][j]}}return M.map(r=>r.slice(n))}
const BASE=[0,1,2].map(r=>{const H=HB[r],th=[SH.mu0,SH.kappa,SH.c,...T0N[r]],C=modelBins(th,H);
  const J=th.map((_,j)=>{const h=1e-6*Math.max(Math.abs(th[j]),0.1),a=th.slice(),b=th.slice();a[j]+=h;b[j]-=h;const ca=modelBins(a,H),cb=modelBins(b,H);return ca.map((v,i)=>(v-cb[i])/(2*h))});
  const sig=[],uc=[];for(let i=1;i<=H;i++){const row=[];for(let k=0;k<MP;k++){const [u,phi]=growth(i+(k+0.5)/MP,th[0],th[1],th[5]);row.push(th[4]*u*((1-th[2])+th[2]*phi))}sig.push(row);uc.push(growth(i+0.5,th[0],th[1],th[5])[0])}
  return {H,C,J,sig,uc}});
function lnoGrid(pv,H){let s=0;for(let k=12;k<=24;k++)s+=pv[k-1];const ref=s/13,n=pv.length,g=[];
  for(let i=1;i<=H;i++){const row=[];for(let k=0;k<MP;k++){const x=(i+(k+0.5)/MP)*12-1,j=Math.min(Math.max(Math.floor(x),0),n-2),f=x-j;row.push(Math.log((pv[j]+f*(pv[j+1]-pv[j]))/ref))}g.push(row)}return g}
function sigK(r,pv){const B=BASE[r],H=B.H,g=lnoGrid(pv,H),Jb=B.sig.map((row,i)=>row.reduce((a,v,k)=>a+v*g[i][k],0)/MP); // dC/dbeta at beta = 0
  const J=[...B.J,Jb],p=J.length,C=B.C,Wt=C.map(c=>1/(c/3600+(0.05*c)**2));
  const Hi=inv(J.map(a=>J.map(b=>a.reduce((q,v,i)=>q+v*Wt[i]*b[i],0))));
  const Kb=C.map((_,i)=>{let q=0;for(let b=0;b<p;b++)q+=Hi[p-1][b]*J[b][i]*Wt[i];return q});
  let v=0;for(let i=0;i<H;i++)for(let j=0;j<H;j++)v+=Kb[i]*((i===j?C[i]/3600:0)+0.0025*C[i]*C[j]*Math.pow(RHO,Math.abs(i-j)))*Kb[j];
  const mean=a=>a.reduce((q,x)=>q+x,0)/a.length,sd=a=>{const m=mean(a);return Math.sqrt(mean(a.map(x=>(x-m)**2)))};
  const o=g.map(row=>mean(row.map(Math.exp))),z=o.map(x=>(x-mean(o))/sd(o)),uz=B.uc.map((u,i)=>u*z[i]),mu=mean(B.uc),muz=mean(uz);
  return {sl:Math.sqrt(v),K:mean(B.uc.map((u,i)=>(u-mu)*(uz[i]-muz)))/(sd(B.uc)*sd(uz))}}
const LV=[0,0.015,0.03,0.06,0.1,0.2],out=[];
out.push('constant of W: '+CW);
out.push('## W on the generator, 20000 probes per level (1 at w = 0): median, mean, 5 %, 95 %');
for(const r of [0,1,2])for(const sd of LV){const rnd=mulberry(77+r*13+Math.round(sd*1000)),n=sd===0?1:20000,v=[];for(let k=0;k<n;k++)v.push(W(synthProbe(r,sd,rnd),HB[r]));
  out.push('W run '+'abc'[r]+' w='+sd+': median '+med(v).toFixed(4)+' mean '+(v.reduce((s,x)=>s+x,0)/n).toFixed(4)+' q05 '+quant(v,.05).toFixed(4)+' q95 '+quant(v,.95).toFixed(4))}
out.push('## sigma_lin and K on the generator, 2000 probes per level (1 at w = 0)');
for(const r of [0,1,2])for(const sd of LV){const rnd=mulberry(500+r*17+Math.round(sd*1000)),n=sd===0?1:2000,v=[],ks=[];for(let k=0;k<n;k++){const q=sigK(r,synthProbe(r,sd,rnd));v.push(q.sl);ks.push(q.K)}
  out.push('run '+'abc'[r]+' w='+sd+': sigma_lin RMS '+Math.sqrt(v.reduce((a,x)=>a+x*x,0)/n).toFixed(3)+' median '+med(v).toFixed(3)+' q05 '+quant(v,.05).toFixed(3)+' q95 '+quant(v,.95).toFixed(3)+' | K median '+med(ks).toFixed(3)+' q10 '+quant(ks,.1).toFixed(3)+' q90 '+quant(ks,.9).toFixed(3))}
// ---- mock shapes: invented from numbers the spec already records (pO2 ranges, reading at the drop,
// positive raw correlation with counts). They are guesses that give the prediction a stated reason.
function mock(r,kind,rnd,nz){const n=Math.ceil(ROWS[r]/300),pv=[],td=[12.92,13.25,13.33][r];
  for(let k=1;k<=n;k++){const t=k/12,[u,phi]=smooth[r][k-1];let v;
    if(kind==='dipThenFall'){const post=t>td?Math.max(0.3/0.92,1-(1-0.3/0.92)*(t-td)/(n/12-td)):1;v=(1-0.33*u*phi/0.9)*(t>td?0.92*post:1)}
    else if(kind==='fallOnly')v=t>td?0.92-(0.92-0.3)*(t-td)/(n/12-td):1-0.08*u;
    else if(kind==='fallThenFlat')v=t>td?Math.max(0.3,0.92-(0.92-0.3)*(t-td)/3):1-0.33*u*phi/0.9;
    else v=t>td?Math.max(13/57,0.7-(0.7-13/57)*(t-td)/4):1-0.3*u;
    pv.push(v*(1+nz*gauss(rnd)))}return pv}
out.push('## mock shapes (invented), with white noise per 5 min sample of relative SD nz');
for(const r of [0,1,2])for(const kind of ['dipThenFall','fallOnly','fallThenFlat','lowAfter'])for(const nz of [0.002,0.01]){const pv=mock(r,kind,mulberry(9),nz),q=sigK(r,pv);
  out.push('run '+'abc'[r]+' '+kind+' nz '+nz+': W '+W(pv,HB[r]).toFixed(4)+' sigma_lin '+q.sl.toFixed(3)+' K '+q.K.toFixed(3))}
console.log(out.join('\n'));
