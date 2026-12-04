
// Independent tabulation of out/arm{k}.tsv by beta-theorist, to check the coder's tables (PLAN Section 6).
// node tab.js [outdir]
const fs=require('fs'),dir=process.argv[2]||'../out';
const OBS=-0.4576264673839577,N={1:300,2:300,3:100,4:100,5:100,6:100,7:100,8:100,9:100};
const num=s=>(s===undefined||s==='-'||s===''||/^nc/.test(s))?null:Number(s);
function load(k){const p=dir+'/arm'+k+'.tsv';if(!fs.existsSync(p))return null;const L=fs.readFileSync(p,'utf8').split('\n').filter(Boolean);const h=L[0].split('\t');return L.slice(1).map(l=>{const c=l.split('\t');if(c.length!==h.length)throw new Error('arm '+k+': '+c.length+' fields, header '+h.length);return Object.fromEntries(h.map((n,i)=>[n,c[i]]))})}
const fr=(k,n)=>{const p=k/n;return k+'/'+n+' = '+(100*p).toFixed(1)+' % '+((k===0||k===n)?'(95 % bound '+(100*(1-Math.pow(0.05,1/n))).toFixed(1)+' %)':'± '+(100*Math.sqrt(p*(1-p)/n)).toFixed(1))};
const qt=(v,p)=>{const s=[...v].sort((a,b)=>a-b);const x=p*(s.length-1),i=Math.floor(x),f=x-i;return s[i]+(i+1<s.length?f*(s[i+1]-s[i]):0)};
const mom=v=>{const n=v.length,m=v.reduce((a,b)=>a+b,0)/n,sd=Math.sqrt(v.reduce((a,b)=>a+(b-m)**2,0)/(n-1));return{n,m,sd}};
const out=[];const P=s=>out.push(s);
for(let k=1;k<=9;k++){const R=load(k);if(!R){P('arm '+k+': no file');continue}const n=R.length;
  P('\n=== arm '+k+': '+n+' lines (planned '+N[k]+')'+(n!==N[k]?'  INCOMPLETE':''));
  const cnt=f=>R.filter(f).length,F=f=>fr(cnt(f),n);
  const st={};R.forEach(r=>st[r.status]=(st[r.status]||0)+1);P('status: '+JSON.stringify(st));
  const b=R.map(r=>num(r.a_beta_iv)),bv=b.filter(x=>x!==null),m=mom(bv);
  P('S1 beta_a: values '+bv.length+', none '+(n-bv.length)+'; mean '+m.m.toFixed(4)+' (SE '+(m.sd/Math.sqrt(m.n)).toFixed(4)+') SD '+m.sd.toFixed(4)+' min '+Math.min(...bv).toFixed(4)+' max '+Math.max(...bv).toFixed(4)+' q01 '+qt(bv,.01).toFixed(4)+' q05 '+qt(bv,.05).toFixed(4)+' q25 '+qt(bv,.25).toFixed(4)+' q50 '+qt(bv,.5).toFixed(4)+' q75 '+qt(bv,.75).toFixed(4)+' q95 '+qt(bv,.95).toFixed(4)+' q99 '+qt(bv,.99).toFixed(4));
  const ba=r=>num(r.a_beta_iv);
  P('S2 beta_a <= OBS: '+F(r=>ba(r)!==null&&ba(r)<=OBS));
  P('S3 |beta_a| >= |OBS|: '+F(r=>ba(r)!==null&&Math.abs(ba(r))>=-OBS));
  P('S4 beta_a < 0: '+F(r=>ba(r)!==null&&ba(r)<0));
  P('S5 T9 (iv): pass '+F(r=>r.t9_iv==='pass')+'; fail '+F(r=>r.t9_iv==='fail')+'; not computable '+F(r=>r.t9_iv==='not computable')+'; other '+cnt(r=>!['pass','fail','not computable'].includes(r.t9_iv)));
  const fall=r=>(r.a_l1==='yes'&&r.a_rung3==='L2')?num(r.a_chi2_L1)-num(r.a_chi2_3):null;
  P('S6 fall on run a >= 5.0951: '+F(r=>fall(r)!==null&&fall(r)>=5.0951));
  const lads=k<=2?['a','b','c']:['a'];
  P('S7 L1 earns: '+lads.map(l=>l+' '+F(r=>r[l+'_l1']==='yes')).join('; '));
  const e=(r,l)=>r[l+'_l1']==='yes'&&r[l+'_l2']==='yes';
  P('S8 L2 earns: '+lads.map(l=>l+' '+F(r=>e(r,l))).join('; '));
  P('   T9: (i) '+['pass','fail','not computable'].map(v=>v+' '+cnt(r=>r.t9_i===v)).join(', ')+'; (ii) '+['pass','fail','not computable'].map(v=>v+' '+cnt(r=>r.t9_ii===v)).join(', ')+'; (iii) '+['pass','fail','not computable'].map(v=>v+' '+cnt(r=>r.t9_iii===v)).join(', '));
  P('   run conditions: '+lads.concat(k<=2?['aFm','aFp']:[]).map(l=>l+': made '+cnt(r=>r[l+'_l1']!=='-')+', check not ok '+cnt(r=>r[l+'_check']!=='-'&&r[l+'_check']!=='ok')+', open>0 '+cnt(r=>num(r[l+'_open'])>0)+', rung3 L0+β '+cnt(r=>r[l+'_rung3']==='L0+β')+', l1 nc '+cnt(r=>r[l+'_l1']==='nc')+', l2 nc '+cnt(r=>r[l+'_l2']==='nc')).join(' | '));
  if(k<=2){
    P('S9 exactly one secondary: '+F(r=>e(r,'b')!==e(r,'c'))+'; both: '+F(r=>e(r,'b')&&e(r,'c')));
    const l1all=r=>['a','b','c'].every(l=>r[l+'_l1']==='yes'),neg=r=>l1all(r)&&['a','b','c'].every(l=>{const x=num(r[l+'_beta_iv']);return x!==null&&x<0});
    P('S10 all three negative: '+F(neg));
    const pat=r=>neg(r)&&r.a_l2==='no'&&r.b_l2==='yes'&&r.c_l2==='yes';
    P('S11 pattern: '+F(pat)+'; S12 pattern and beta_a <= OBS: '+F(r=>pat(r)&&ba(r)<=OBS));
    const Fh=R.map(r=>num(r.F)).filter(x=>x!==null),mf=mom(Fh);P('F-hat: n '+mf.n+' mean '+mf.m.toFixed(4)+' SD '+mf.sd.toFixed(4));
    const rows={};R.forEach(r=>rows[r.band_row]=(rows[r.band_row]||0)+1);P('band rows (all): '+JSON.stringify(rows));
    const B=R.filter(r=>Number(r.rep)<100),withBand=B.filter(r=>r.aFm_l1!=='-');
    const tri=r=>[num(r.a_beta_iv),num(r.aFm_beta_iv),num(r.aFp_beta_iv)];
    P('band ladders: replicates 0-99: '+B.length+', with band ladders '+withBand.length);
    P('S13 negative at F, F-, F+: '+fr(B.filter(r=>tri(r).every(x=>x!==null&&x<0)).length,B.length));
    for(const [lab,S] of [['all',B],['row 0.01',B.filter(r=>r.band_row==='0.01')],['row 0.005',B.filter(r=>r.band_row==='0.005')]]){
      const d=S.map(r=>{const t=tri(r);return t[1]===null||t[2]===null?null:t[2]-t[1]}),dv=d.filter(x=>x!==null);if(!dv.length){P('S14 '+lab+': none');continue}const md=mom(dv);
      P('S14 '+lab+': n '+S.length+', with a difference '+dv.length+'; mean '+md.m.toFixed(4)+' (SE '+(md.sd/Math.sqrt(md.n)).toFixed(4)+') SD '+md.sd.toFixed(4)+'; <= -0.7474: '+fr(dv.filter(x=>x<=-0.7474).length,S.length))}
  }
  for(const l of ['a','b','c']){const c=R.map(r=>num(r['coll_'+l])).filter(x=>x!==null&&!Number.isNaN(x));P('collinearity '+l+': n '+c.length+' median '+qt(c,.5).toFixed(4)+' 10% '+qt(c,.1).toFixed(4)+' 90% '+qt(c,.9).toFixed(4))}
}
console.log(out.join('\n'));
