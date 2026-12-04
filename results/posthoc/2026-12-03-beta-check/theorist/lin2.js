
// Linearised Monte Carlo of the ladder outcomes, for the predictions of PLAN.md. Written by beta-theorist before
// any study run. It does not use the repository's generator and makes no fit with the merged code: around the truth
// every model is replaced by its first-order expansion, noise is Gaussian with the generator's covariance, and each
// "fit" is one weighted linear least-squares solve. Bounds (c_mu <= 1, kappa >= 1e-3, A, G >= 0) are ignored.
// node lin2.js
const {mulberry,ar1,probe,binsOf,model}=require('./lin.js');
function gauss(r){let u=0;while(u===0)u=r();return Math.sqrt(-2*Math.log(u))*Math.cos(2*Math.PI*r())}
function solve(A,b){const n=A.length,M=A.map((r,i)=>[...r,b[i]]);for(let c=0;c<n;c++){let p=c;for(let r=c+1;r<n;r++)if(Math.abs(M[r][c])>Math.abs(M[p][c]))p=r;[M[c],M[p]]=[M[p],M[c]];for(let r=0;r<n;r++)if(r!==c){const f=M[r][c]/M[c][c];for(let j=c;j<=n;j++)M[r][j]-=f*M[c][j]}}return M.map((r,i)=>r[n]/r[i])}
// weighted least squares of target on columns cols of J; returns coefficients and the chi2 left
function wls(J,cols,W,y){const A=cols.map(a=>cols.map(b=>J[a].reduce((s,v,i)=>s+v*W[i]*J[b][i],0))),g=cols.map(a=>J[a].reduce((s,v,i)=>s+v*W[i]*y[i],0));
  const x=solve(A,g);let chi=0;for(let i=0;i<y.length;i++){let m=0;for(let k=0;k<cols.length;k++)m+=J[cols[k]][i]*x[k];chi+=W[i]*(y[i]-m)**2}return {x,chi}}
const FX={F:76.87937116815307,Te:9.637668169384948,t0:0},ROWS=[85043,71170,62142],DEPTH=[0.3,0.7,0.4];
const L1T={sh:[0.2996,0.0687,0.9771],n:[[18.6933,1545.0255,9.9968],[57.2064,2030.5179,10.3512],[504.0382,1919.5976,10.5894]]};
const L2T={sh:[0.3225,0.0769,0.9864],n:[[51.1847,1477.5007,10.1771],[74.4753,2266.0894,10.5207],[543.3741,1722.5312,10.7351]]};
const OBS=-0.4576264673839577;
function arm(name,T,beta,osd,ssys,N,seed){
  const rnd=mulberry(seed),rho=Math.exp(-1);const c={n:0,le:0,abs:0,neg3:0,eP:0,eB:0,eC:0,one:0,both:0,pat:0,ins:0,sb:0,sb2:0};const betas=[];
  for(let rep=0;rep<N;rep++){
    const R=[0,1,2].map(r=>{const bins=binsOf(ROWS[r]),w=ar1(Math.ceil(ROWS[r]/3600),osd,rnd);const th=[...T.sh,beta,...T.n[r]];
      const lno=probe(ROWS[r],DEPTH[r],w,{mu0:th[0],kappa:th[1]},th[6]);const C=model(th,bins,lno,FX);
      const J=th.map((_,j)=>{const h=1e-6*Math.max(Math.abs(th[j]),0.1);const a=th.slice(),b=th.slice();a[j]+=h;b[j]-=h;const ca=model(a,bins,lno,FX),cb=model(b,bins,lno,FX);return ca.map((v,i)=>(v-cb[i])/(2*h))});
      const e=ar1(bins.length,ssys,rnd);const eps=C.map((c,i)=>c*e[i]+Math.sqrt(c/3600)*gauss(rnd));
      return {C,J,W:C.map(c=>1/(c/3600+(0.05*c)**2)),eps}});
    const lad=[0,1,2].map(k=>{const cal=R[k];
      const f2=wls(cal.J,[0,1,2,3,4,5,6],cal.W,cal.eps);
      const y1=cal.eps.map((v,i)=>v+beta*cal.J[3][i]);const f1=wls(cal.J,[0,1,2,4,5,6],cal.W,y1);
      const d2=f2.x.slice(0,4),d1=[f1.x[0],f1.x[1],f1.x[2],-beta];
      const falls=[0,1,2].filter(h=>h!==k).map(h=>{const H=R[h];const chi=d=>wls(H.J,[4,5,6],H.W,H.eps.map((v,i)=>v-d[0]*H.J[0][i]-d[1]*H.J[1][i]-d[2]*H.J[2][i]-d[3]*H.J[3][i])).chi;return chi(d1)-chi(d2)});
      return {b:beta+f2.x[3],ins:f1.chi-f2.chi,earn:falls[0]+falls[1]>=9&&falls[0]>0&&falls[1]>0}});
    c.n++;const b=lad[0].b;betas.push(b);c.sb+=b;c.sb2+=b*b;c.le+=b<=OBS;c.abs+=Math.abs(b)>=-OBS;const neg=lad.every(l=>l.b<0);c.neg3+=neg;
    c.eP+=lad[0].earn;c.eB+=lad[1].earn;c.eC+=lad[2].earn;c.one+=(lad[1].earn!==lad[2].earn);c.both+=lad[1].earn&&lad[2].earn;c.pat+=(!lad[0].earn&&lad[1].earn&&lad[2].earn&&neg);c.ins+=lad[0].ins>=5.0951}
  betas.sort((a,b)=>a-b);const q=p=>betas[Math.floor(p*(N-1))].toFixed(3),f=k=>(100*c[k]/N).toFixed(1)+'%';const m=c.sb/N;
  console.log(name+': N '+N+' | beta^_a mean '+m.toFixed(3)+' SD '+Math.sqrt(c.sb2/N-m*m).toFixed(3)+' q05 '+q(.05)+' q50 '+q(.5)+' q95 '+q(.95)+' | <= obs '+f('le')+' | abs >= obs '+f('abs')+' | negative in all three '+f('neg3')+' | L2 earns: primary '+f('eP')+' sec b '+f('eB')+' sec c '+f('eC')+' exactly one sec '+f('one')+' both sec '+f('both')+' | pattern '+f('pat')+' | in-sample fall on a >= 5.0951 '+f('ins'))}
const N=1500;
arm('A0  beta 0, L1 truths, O_SD 0.1, sys 0.05',L1T,0,0.1,0.05,N,11);
arm('B0  beta -0.4576, L2 truths, O_SD 0.1, sys 0.05',L2T,-0.4576,0.1,0.05,N,12);
arm('B1  beta -0.4576, L1 truths, O_SD 0.1, sys 0.05',L1T,-0.4576,0.1,0.05,N,13);
arm('A-s02  beta 0, sys 0.02',L1T,0,0.1,0.02,N,14);
arm('A-s08  beta 0, sys 0.08',L1T,0,0.1,0.08,N,15);
arm('A-o03  beta 0, O_SD 0.03',L1T,0,0.03,0.05,N,16);
arm('A-o00  beta 0, O_SD 0',L1T,0,0,0.05,N,17);
arm('B-o03  beta -0.4576, L2 truths, O_SD 0.03',L2T,-0.4576,0.03,0.05,N,18);
arm('B-o00  beta -0.4576, L2 truths, O_SD 0',L2T,-0.4576,0,0.05,N,19);
