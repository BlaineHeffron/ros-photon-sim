
// Linearised scatter of the fitted oxygen exponent on run a (and on runs b, c as calibration runs)
// under the study's generator. No counts are drawn and no fit is made: the only random numbers are
// the probe fluctuation w, which sets the design matrix. Written by beta-theorist before any study
// run, to give the predictions of PLAN.md a stated reason. node lin.js
function mulberry(a){return function(){a|=0;a=a+0x6D2B79F5|0;let t=Math.imul(a^a>>>15,1|a);t=t+Math.imul(t^t>>>7,61|t)^t;return((t^t>>>14)>>>0)/4294967296}}
function gauss(r){let u=0;while(u===0)u=r();return Math.sqrt(-2*Math.log(u))*Math.cos(2*Math.PI*r())}
function ar1(n,sd,r){const rho=Math.exp(-1);let e=sd*gauss(r);const o=[];for(let i=0;i<n;i++){o.push(e);e=rho*e+sd*Math.sqrt(1-rho*rho)*gauss(r)}return o}
function growth(t,mu0,kappa,th){ // Eq. 3 closed form, bisection on ln-odds
  const rhs=(1+kappa)*mu0*(t-th)+(1+kappa)*Math.log(0.5)-kappa*Math.log(0.5);
  let lo=-60,hi=60;for(let k=0;k<52;k++){const z=(lo+hi)/2;const lu=-Math.log1p(Math.exp(-z)),l1u=-Math.log1p(Math.exp(z));
    if((1+kappa)*lu-kappa*l1u<rhs)lo=z;else hi=z}
  const z=(lo+hi)/2,u=1/(1+Math.exp(-z));return [u,(1+kappa)*(1-u)/(1+kappa-u)]}
const ell=(t,Te,t0)=>Math.log(1+Te/(t+t0))/Math.log(1+Te/(0.5+t0));
function probe(rows,d,w,sh,th){ // samples every 300 s; returns function ln o(t)
  const n=Math.ceil(rows/300),pt=[],pv=[];
  for(let k=1;k<=n;k++){const t=k/12;const[u,phi]=growth(t,sh.mu0,sh.kappa,th);pt.push(t);pv.push((1-d*u*phi)*(1+w[Math.ceil(t-1e-9)-1]))}
  let s=0,c=0;for(let k=0;k<n;k++)if(pt[k]>=1-1e-9&&pt[k]<=2+1e-9){s+=pv[k];c++}
  const ref=s/c;
  return t=>{const x=t*12-1;const k=Math.min(Math.max(Math.floor(x),0),n-2);const f=x-k;return Math.log((pv[k]+f*(pv[k+1]-pv[k]))/ref)}}
function binsOf(rows){const b=[];for(let i=1;i<Math.ceil(rows/3600);i++){const n=Math.min((i+1)*3600,rows)-i*3600;if(5*n>=4*3600)b.push(i)}return b}
function model(th,bins,lno,fx){ // th=[mu0,kappa,c,beta,A,G,thalf]
  return bins.map(i=>{let s=0;const m=20;for(let k=0;k<m;k++){const t=i+(k+0.5)/m;const[u,phi]=growth(t,th[0],th[1],th[6]);
    s+=fx.F+th[4]*ell(t,fx.Te,fx.t0)+th[5]*u*((1-th[2])+th[2]*phi)*Math.exp(th[3]*lno(t))}return s/m})}
function inv(A){const n=A.length,M=A.map((r,i)=>[...r,...r.map((_,j)=>+(i===j))]);for(let c=0;c<n;c++){let p=c;for(let r=c+1;r<n;r++)if(Math.abs(M[r][c])>Math.abs(M[p][c]))p=r;[M[c],M[p]]=[M[p],M[c]];const d=M[c][c];for(let j=0;j<2*n;j++)M[c][j]/=d;for(let r=0;r<n;r++)if(r!==c){const f=M[r][c];for(let j=0;j<2*n;j++)M[r][j]-=f*M[c][j]}}return M.map(r=>r.slice(n))}
// covariance of the free parameters idx and their shift per unit of dF and dTe
function lin(th,idx,bins,lno,fx,sTrue,sFit){
  const C=model(th,bins,lno,fx),nb=bins.length;
  const J=idx.map(j=>{const h=1e-6*Math.max(Math.abs(th[j]),0.1);const a=th.slice(),b=th.slice();a[j]+=h;b[j]-=h;const ca=model(a,bins,lno,fx),cb=model(b,bins,lno,fx);return ca.map((v,i)=>(v-cb[i])/(2*h))});
  const W=C.map(c=>1/(c/3600+(sFit*c)**2)),p=idx.length,rho=Math.exp(-1);
  const H=idx.map((_,a)=>idx.map((_,b)=>{let s=0;for(let i=0;i<nb;i++)s+=J[a][i]*W[i]*J[b][i];return s}));
  const Hi=inv(H);
  const K=idx.map((_,a)=>C.map((_,i)=>{let s=0;for(let b=0;b<p;b++)s+=Hi[a][b]*J[b][i]*W[i];return s})); // theta-hat = K (y - C)
  const Sig=(i,j)=>(i===j?C[i]/3600:0)+sTrue*sTrue*C[i]*C[j]*Math.pow(rho,Math.abs(i-j));
  const cov=idx.map((_,a)=>idx.map((_,b)=>{let s=0;for(let i=0;i<nb;i++)for(let j=0;j<nb;j++)s+=K[a][i]*Sig(i,j)*K[b][j];return s}));
  const dF=K.map(r=>-r.reduce((s,v)=>s+v,0)); // model too high by 1 cps in every bin
  const h=1e-5,la=model(th,bins,lno,{...fx,Te:fx.Te+h}),lb=model(th,bins,lno,{...fx,Te:fx.Te-h});
  const dTe=K.map(r=>-r.reduce((s,v,i)=>s+v*(la[i]-lb[i])/(2*h),0));
  // expected chi2 fall L1 -> L2 in sample is 1 under the weights; the non-centrality for a true beta is beta^2 / var_w(beta)
  const covW=Hi; return {C,cov,dF,dTe,covW}}
// S2 calibration: F, A, T_e (t0 on its bound 0) or with t0 free
function s2(fx,A,rows,sd,free){const bins=binsOf(rows),f=v=>bins.map(i=>{let s=0;for(let k=0;k<60;k++){const t=i+(k+0.5)/60;s+=v[0]+v[1]*ell(t,v[2],v[3])}return s/60});
  const th=[fx.F,A,fx.Te,fx.t0],C=f(th),idx=free?[0,1,2,3]:[0,1,2];
  const J=idx.map(j=>{const h=j===3?1e-6:1e-6*Math.max(Math.abs(th[j]),1);const a=th.slice(),b=th.slice();a[j]+=h;if(j!==3)b[j]-=h;const ca=f(a),cb=f(b);return ca.map((v,i)=>(v-cb[i])/(j===3?h:2*h))});
  const W=C.map(c=>1/(c/3600+(0.05*c)**2)),rho=Math.exp(-1),nb=bins.length,p=idx.length;
  const Hi=inv(idx.map((_,a)=>idx.map((_,b)=>J[a].reduce((s,v,i)=>s+v*W[i]*J[b][i],0))));
  const K=idx.map((_,a)=>C.map((_,i)=>{let s=0;for(let b=0;b<p;b++)s+=Hi[a][b]*J[b][i]*W[i];return s}));
  const Sig=(i,j)=>(i===j?C[i]/3600:0)+sd*sd*C[i]*C[j]*Math.pow(rho,Math.abs(i-j));
  const cov=idx.map((_,a)=>idx.map((_,b)=>{let s=0;for(let i=0;i<nb;i++)for(let j=0;j<nb;j++)s+=K[a][i]*Sig(i,j)*K[b][j];return s}));
  return {bins:nb,sdF:Math.sqrt(cov[0][0]),sdTe:Math.sqrt(cov[2][2]),corrFTe:cov[0][2]/Math.sqrt(cov[0][0]*cov[2][2]),cov}}
module.exports={mulberry,ar1,growth,ell,probe,binsOf,model,lin,s2};
if(require.main===module){
  const FX={F:76.87937116815307,Te:9.637668169384948,t0:0},AS2=76.48772084640001;
  const ROWS=[85043,71170,62142],DEPTH=[0.3,0.7,0.4];
  const T0={sh:{mu0:0.2996,kappa:0.0687,c:0.9771,beta:0},n:[[18.6933,1545.0255,9.9968],[57.2064,2030.5179,10.3512],[504.0382,1919.5976,10.5894]]};
  const T1={sh:{mu0:0.3225,kappa:0.0769,c:0.9864,beta:-0.4576},n:[[51.1847,1477.5007,10.1771],[74.4753,2266.0894,10.5207],[543.3741,1722.5312,10.7351]]};
  const out=[];const P=(...a)=>out.push(a.join(' '));
  for(const sd of [0,0.0057,0.01,0.02]){for(const free of [false,true]){const r=s2(FX,AS2,63408,sd,free);P('S2 scatter',sd,'t0',free?'free':'on bound','bins',r.bins,'SD(F)',r.sdF.toFixed(2),'SD(Te)',r.sdTe.toFixed(2),'corr',r.corrFTe.toFixed(3))}}
  for(const [name,T] of [['beta=0 (L1 truths)',T0],['beta=-0.4576 (L2 truths)',T1]])
   for(const osd of [0.1,0.03,0])for(const ssys of [0.05,0.02,0.08]){ if(osd!==0.1&&ssys!==0.05)continue;
    for(let r=0;r<3;r++){
      const rnd=mulberry(1000+r),nrep=osd===0?1:40;let v=0,vw=0,dF=0,dTe=0,sds=[];let cF=null;
      for(let k=0;k<nrep;k++){const w=ar1(Math.ceil(ROWS[r]/3600),osd,rnd);const th=[T.sh.mu0,T.sh.kappa,T.sh.c,T.sh.beta,...T.n[r]];
        const lno=probe(ROWS[r],DEPTH[r],w,T.sh,T.n[r][2]);const L=lin(th,[0,1,2,3,4,5,6],binsOf(ROWS[r]),lno,{...FX},ssys,0.05);
        v+=L.cov[3][3];vw+=L.covW[3][3];dF+=L.dF[3];dTe+=L.dTe[3];sds.push(Math.sqrt(L.cov[3][3]))}
      sds.sort((a,b)=>a-b);
      P(name,'| O_SD',osd,'| sys',ssys,'| calibration run','abc'[r],'| SD(beta^) RMS over probes',Math.sqrt(v/nrep).toFixed(3),'median',sds[sds.length>>1].toFixed(3),'10-90%',sds[Math.floor(.1*sds.length)].toFixed(3)+'-'+sds[Math.floor(.9*sds.length)].toFixed(3),'| SD if noise were as weighted',Math.sqrt(vw/nrep).toFixed(3),'| d beta^/dF per cps',(dF/nrep).toFixed(4),'| d beta^/dTe per h',(dTe/nrep).toFixed(4))}}
  console.log(out.join('\n'))}
