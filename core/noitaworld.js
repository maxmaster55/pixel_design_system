/* NoitaWorld: seeded, colourful falling-sand pixel worlds for the Glowgrid world layer. No dependencies.

   NoitaWorld.draw(canvas, { seed, biome, cell, fps })  paint and animate a world into a canvas; returns { stop(), seed, biome }
     seed   number or string (strings are FNV-1a hashed). Same seed, same world. Record it on every scene.
     biome  optional key, name or index from NoitaWorld.biomes; omitted = the seed picks it
     cell   screen pixels per world pixel (3 default, 4 for hero art); the canvas is sized by CSS
     fps    animation rate (12 default). Under prefers-reduced-motion one still frame is drawn.
   NoitaWorld.make(w, h, opts)    the world without a canvas: { w, h, buf (Uint32 ABGR), step(), biome, seed }
   NoitaWorld.info(seed, biome)   { seed, key, name, light, materials, props } for captions and readouts
   NoitaWorld.seed(value)         the numeric seed a value hashes to
   NoitaWorld.biomes              the biome table (key, name, ramp, wall, ore, light, liquid, materials, props)

   Pipeline: 1 terrain (noise + cellular smoothing, or dunes / isles / vault / temple shapes), 2 depth-shaded
   solids with ore veins, 3 liquids poured and settled by simulation, 4 sand pours and falls, 5 props,
   6 stepped three-ring light halos, 7 scrolling wall layer, 8 composed base, 9 per-frame animation
   (sand, shimmer, falls, flicker, particles). The biome and liquid colours come from tokens.json "world". */
(function(G){
var MI=Math.imul,fl=Math.floor,ab=Math.abs,P=128;
function C(h){var n=parseInt(h,16);return(255<<24|(n&255)<<16|(n&65280)|n>>>16)>>>0}
function X(a,b,t){var r=a&255,g=a>>8&255,c=a>>16&255;r+=((b&255)-r)*t;g+=((b>>8&255)-g)*t;c+=((b>>16&255)-c)*t;return(255<<24|c<<16|g<<8|r)>>>0}
function S(s){if(typeof s=='number')return s>>>0;s=String(s).trim();if(/^(0x[0-9a-f]+|\d+)$/i.test(s))return Number(s)>>>0;var h=2166136261;for(var i=0;i<s.length;i++){h^=s.charCodeAt(i);h=MI(h,16777619)}return h>>>0}
function M(a){return function(){a=a+0x6D2B79F5|0;var t=MI(a^a>>>15,1|a);t=t+MI(t^t>>>7,61|t)^t;return((t^t>>>14)>>>0)/4294967296}}
function NZ(r){var p=new Float32Array(4096);for(var i=0;i<4096;i++)p[i]=r();
 function v(a,b,q){if(q)a=(a%q+q)%q;return p[(MI(a,73856093)^MI(b,19349663))&4095]}
 function n(x,y,s,q){var fx=x/s,fy=y/s,ix=fl(fx),iy=fl(fy),tx=fx-ix,ty=fy-iy;tx=tx*tx*(3-2*tx);ty=ty*ty*(3-2*ty);var a=v(ix,iy,q),b=v(ix+1,iy,q),c=v(ix,iy+1,q),d=v(ix+1,iy+1,q);return a+(b-a)*tx+(c-a+(a-b-c+d)*tx)*ty}
 return function(x,y,s,q){return n(x,y,s,q)*.55+n(x+71,y+13,s/2,q*2)*.3+n(x+5,y+97,s/4,q*4)*.15}}
// biome: k key,n name,s shape,w wall/sky layers,t terrain ramp dark->lit edge,o ore/glow,l light,q/q2 liquids,f falls(l=liquid,s=sand),sc sand,v vine,x particles,p props,d density,m materials
var B=[
{k:'mines',n:'Rustvein Mines',s:'cave',w:['140d0a','23170f','3a2618'],t:['2e1d12','4e3220','70482c','946238','d49a54'],o:'f2c443',l:'ffb24a',q:'water',q2:'oil',f:'s',sc:['c49a5c','a07a44'],v:'7a5a30',x:'dust,ember',p:'torch,torch,chest,skull,potion,ruin,vine',d:.5,m:'rock, gold vein, water, oil, sand'},
{k:'coal',n:'Cinder Pits',s:'cave',w:['0a0808','151010','241a16'],t:['141010','201a17','2e2621','40352e','ff7420'],o:'ff4a12',l:'ff6a20',q:'oil',q2:'lava',f:'sl',sc:['2a2422','4a3e38'],x:'ember,smoke',p:'torch,skull,potion,chest,ruin',d:.5,m:'coal, ember seam, oil, lava, coal dust'},
{k:'frost',n:'Rimeglass Depths',s:'cave',w:['081a33','0f2a52','18427e'],t:['1d4078','2c5e9e','447fc0','70aee0','f0fbff'],o:'a8f0ff',l:'8ae6ff',q:'ice',q2:'water',f:'l',x:'snow',p:'icicle,icicle,icicle,crystal,chest,skull',d:.48,m:'blue ice, snow, frozen water, water'},
{k:'fungal',n:'Sporebloom Hollow',s:'cave',w:['16061f','250a33','3a1050'],t:['2c0f3e','481a5e','6a2682','8c34a4','ff4fd0'],o:'3cf0c8',l:'ff5ce0',q:'slime',f:'l',v:'c040ff',x:'spore',p:'mush,mush,mush,mush2,mush2,vine,vine,potion',d:.5,ov:.004,m:'fungal rock, glow moss, slime, spores'},
{k:'jungle',n:'Verdant Tangle',s:'cave',w:['061a10','0d2a1a','17442c'],t:['183818','245220','326e2a','4a9234','8fe048'],o:'ff5aa8',l:'eaff70',q:'water',f:'lw',v:'3cc040',x:'fly,fly,fly,petal',p:'vine,vine,vine,vine,vine,flower,mush2,mush2,ruin',d:.46,ov:.01,pm:.5,m:'soil, grass, water, waterfall'},
{k:'magma',n:'Magma Cradle',s:'cave',w:['1c0604','2e0a06','4a1208'],t:['2a0a08','46120e','681c12','8c2a16','ffa828'],o:'ffd23a',l:'ff7018',q:'lava',f:'l',x:'ember,smoke',p:'crystal,skull,crystal,torch',d:.5,m:'basalt, magma seam, lava, lavafall'},
{k:'vault',n:'Drowned Vault',s:'vault',w:['041416','0a2426','10383a'],t:['0e3234','184a4c','246668','328886','78e0cc'],o:'ffc43a',l:'58ff88',q:'toxic',q2:'water',f:'l',x:'bubble',p:'pipe,pipe,lamp,lamp,lamp,chest,potion',d:.52,m:'teal plate, rivets, toxic sludge, water'},
{k:'dunes',n:'Sunscar Dunes',s:'dunes',w:['2f7ad8','5aa6ec','98d2fa','fff6e0','e8b06a'],t:['8a5418','b0782c','d09a3c','e8ba58','fff0a0'],o:'ff7a2c',l:'fff2b8',q:'water',q2:'oil',f:'s',sc:['f0c860','d8a840'],x:'dust',p:'cactus,cactus,skull,chest,ruin',d:.5,m:'sandstone, gold sand, oasis water, oil'},
{k:'isles',n:'Cloudreach Isles',s:'isles',w:['5aa2ec','88c4f6','bce0ff','ffffff','a6c6e6'],t:['5c4c70','7a6690','9884ac','b8a8c8','6ade52'],o:'ffe070',l:'fffbd8',q:'water',f:'lw',v:'4ac040',x:'petal',p:'flower,flower,flower,vine,ruin,chest',d:.5,m:'sky rock, grass, water, cloud'},
{k:'maw',n:'Ashen Maw',s:'cave',w:['160204','260408','3e060c'],t:['1e0606','380a0c','580e12','7c1418','ff3426'],o:'b88a70',l:'ff3a24',q:'blood',q2:'lava',f:'l',x:'ash,ember,ember',p:'skull,skull,skull,torch,candle',d:.5,ov:.005,pm:.3,ng:1,m:'flesh rock, bone, blood, lava'},
{k:'prism',n:'Prism Grotto',s:'cave',w:['0c0820','150f36','231a54'],t:['1a1640','28225e','3a3282','4e46a6','8ae8ff'],o:'ff78f0',l:'6af0ff',q:'glow',f:'',x:'spark',p:'crystal,crystal,crystal2,crystal2,crystal2,potion',d:.48,m:'prism rock, crystal, glow water'},
{k:'sanctum',n:'Gilded Sanctum',s:'temple',w:['2a2216','3a3020','4c3e28'],t:['5c4a2c','8a7046','b89c6a','e0c894','fff6dc'],o:'ffd23a',l:'ffe48a',q:'water',f:'s',sc:['ffd860','e8b83c'],x:'mote',p:'candle,candle,candle,banner,banner,chest,potion',d:.55,m:'white stone, gold trim, holy water, gold dust'}];
var LQ={water:['1e4fa0','3a7ee0','9ad4ff'],lava:['c0300a','f06a18','ffd048'],toxic:['3a7a10','6ab828','d0f868'],blood:['500810','8a1020','e03a4a'],oil:['141008','2a2214','6a5a3a'],slime:['5a1080','9a30c8','f090ff'],ice:['5a9ad0','9ad0f0','eafaff'],glow:['106a8a','20b8d0','b0faff']},HOT={lava:1,toxic:1,slime:1,glow:1};
var FX={w:'6a4020',W:'8a5a30',b:'e8e0c8',B:'a89c80',k:'1a1418',g:'b8c0d0',Y:'e8b83c',y:'9a6a1a',I:'bfeaff',i:'ffffff',G:'3aa030',s:'e8d8e8',F:'ffb030',X:'d02838'};
// sprites: a anchor (f floor,c ceiling), s rows, r light radius
var SP={torch:{a:'f',s:['.F.','FFF','.F.','.w.','.w.','.W.'],r:10},candle:{a:'f',s:['F','Y','b','b','B'],r:6},
crystal:{a:'f',s:['...c...','..cC..c','..cCDcC','.ccCDCD','.cCCDCD','cCCCDDD'],r:9},crystal2:{a:'f',s:['..e..','.eE..','.eEH.','eEEHe','eEEHH','EEEHH','EEHHH'],r:9,o:1},
mush:{a:'f',s:['.cCCc.','CCcCCC','CCCCcC','..ss..','..ss..','..ss..'],r:7},mush2:{a:'f',s:['.CC.','CcCC','.s..','.s..'],r:4},
chest:{a:'f',s:['.yyyy.','yYYYYy','yyYyyy','yYkYYy','yyyyyy']},potion:{a:'f',s:['.k.','.g.','gPg','PPP','gPg'],r:5},
skull:{a:'f',s:['.bbb.','bkbkb','.bBb.','bBbBb']},cactus:{a:'f',s:['.G..','.G.G','GGGG','.G..','.G..']},flower:{a:'f',s:['.O.','OYO','.G.','.G.']},
icicle:{a:'c',s:['III','IiI','.I.','.I.','.i.']},lamp:{a:'c',s:['k','L'],r:5,bl:1},banner:{a:'c',s:['YYY','XXX','XYX','XXX','X.X']}};
var PK={ember:['fff0a0 ffb030 ff6018',0,-.45,.35,0,34,'L'],smoke:['4a3c3c 5e4a46 3a2e30',0,-.22,.2,0,60,'S'],snow:['ffffff d8f0ff a8d8ff',0,.32,.3,0,300,'T'],
spore:['ffa0f0 e060ff 80fff0',0,-.12,.25,0,120,'A'],fly:['f4ff78 c8ff30',0,0,.5,0,150,'A',1],petal:['ffb0d8 fff0f8 ff7ab0',.15,.22,.25,0,300,'T'],
bubble:['',0,-.3,.15,0,60,'Q'],spark:['ffffff ff9af8 a0f8ff',0,0,0,0,10,'L',1],mote:['fff4b0 ffd860',0,-.12,.2,0,140,'A'],ash:['a09090 6a5a5a ff5030',.05,.18,.25,0,200,'T'],
dust:['c0aa88 8a7a60',.08,.02,.15,0,150,'A'],splash:['',0,-.7,.3,.14,12,'']};
function pick(o,r){var i=fl(r()*B.length);if(o!=null){for(var j=0;j<B.length;j++)if(B[j].k==o||B[j].n==o||j===o)i=j}return B[i]}
function make(gw,gh,o){o=o||{};
var seed=S(o.seed==null?0:o.seed),r=M(seed),b=pick(o.biome,r),ra=M(seed^0x9e3779b9),nz=NZ(r),N=gw*gh,i,j,x,y,k,
m=new Uint8Array(N),col=new Uint32Array(N),pc=new Uint32Array(N),pp=new Uint8Array(N),dp=new Uint8Array(N),near=new Uint8Array(N),lv=new Uint8Array(N),lk=new Uint8Array(N),
base=new Uint32Array(N),buf=new Uint32Array(N),T=b.t.map(C),W=b.w.map(C),O=C(b.o),L=C(b.l),WH=C('ffffff'),BK=C('000000'),sky=b.s=='dunes'||b.s=='isles',
lights=[],LC=[],flick=[],blink=[],glint=[],surf=[],liq=[],falls=[],sandE=[],grains=[],ps=[],af=[],fr=0,sc=(b.sc||[b.t[4],b.t[3]]).map(C),
sz=Math.max(9,Math.min(40,gh/4)),at=function(x,y){return x<0||y<0||x>=gw||y>=gh?1:m[y*gw+x]},R=function(a,c){a=fl(a);return a+fl(r()*(fl(c)-a+1))};
// 1 terrain
var dm=o.demo;if(dm)for(i=0;i<N;i++)m[i]=i<2*gw||i>=N-3*gw?1:0;else if(sky){var ph=r()*6;for(x=0;x<gw;x++){var hg=b.s=='dunes'?gh*.55+Math.sin(x*.05+ph)*gh*.07+(nz(x,0,24)-.5)*gh*.2:gh+9;
 for(y=0;y<gh;y++)m[y*gw+x]=y>hg&&!(y>hg+5&&nz(x,y,sz*.7)>.62)?1:0}
 if(b.s=='isles')for(k=2+fl(gw/55);k--;){var cx=R(0,gw),cy=R(gh*.22,gh*.82),hw=R(7,Math.max(9,gw/7));for(x=cx-hw;x<=cx+hw;x++){var t=(x-cx)/hw,tp=cy-fl(nz(x,cy,6)*3),bt=cy+fl((1-t*t)*hw*.6*(.5+nz(x,cy*2,4)*.7));for(y=tp;y<=bt;y++)if(x>=0&&x<gw&&y>=0&&y<gh)m[y*gw+x]=1}}
 else{var px=R(gw*.2,gw*.8),py=0;while(py<gh-1&&!m[py*gw+px])py++;var pH=R(8,gh*.28);for(j=0;j<pH;j++)for(x=px-pH+j;x<=px+pH-j;x++)if(x>=0&&x<gw&&py-j>0)m[(py-j)*gw+x]=2}}
else{for(y=0;y<gh;y++)for(x=0;x<gw;x++){var e=Math.min(y,gh-1-y)/gh;m[y*gw+x]=nz(x,y,sz)+(e<.14?(.14-e)*3:0)>b.d?1:0}
 for(k=0;k<2;k++){var m2=m.slice();for(y=0;y<gh;y++)for(x=0;x<gw;x++){var c=0;for(j=-1;j<2;j++)for(var q=-1;q<2;q++)if(j|q)c+=at(x+q,y+j)?1:0;i=y*gw+x;m2[i]=c>4?1:c<4?0:m[i]}m=m2}
 if(b.s!='cave')for(k=2+fl(N/7000);k--;){var rw=R(12,30),rh=R(8,14),rx=R(0,gw-rw),ry=R(2,gh-rh-2);for(y=ry;y<ry+rh;y++)for(x=rx;x<rx+rw;x++){i=y*gw+x;m[i]=y<ry+2||y>=ry+rh-2||x<rx+2||x>=rx+rw-2?(m[i]||y>=ry+rh-2||y<ry+2?2:0):0}}}
// 2 depth + colour of solids
for(i=0;i<N;i++)dp[i]=m[i]?9:0;
for(k=1;k<6;k++)for(y=0;y<gh;y++)for(x=0;x<gw;x++){i=y*gw+x;if(dp[i]==9&&(!at(x-1,y)||!at(x+1,y)||!at(x,y-1)||!at(x,y+1)||(k>1&&(dp[i-1]==k-1||dp[i+1]==k-1||(y&&dp[i-gw]==k-1)||(y<gh-1&&dp[i+gw]==k-1)))))dp[i]=k}
for(y=0;y<gh;y++)for(x=0;x<gw;x++){i=y*gw+x;var d=dp[i];if(!d)continue;
 if(m[i]==2){var br=b.s=='vault'?(x%8==0||y%5==0):(y%3==2||(x+(fl(y/3)%2)*3)%6==0);col[i]=br?T[1]:(b.s=='vault'&&x%8==1&&y%5==1?O:!at(x,y-1)?T[4]:T[3]);if(br&&b.s=='temple'&&y%9==2)col[i]=O;continue}
 var tx=nz(x*2,y*3,6,0),dz=(x+y)&1,ix=d==1?(!at(x,y-1)?4:3):d==2?(tx>.45||dz?3:2):1+(tx>.58||(tx>.54&&dz)?1:0)-(tx<.36||(tx<.4&&dz)?1:0);col[i]=T[ix];
 if(d==2&&!at(x,y-2)&&!at(x,y-3)&&b.v&&r()<.3)col[i]=T[4];
 var ov=nz(x+300,y,7,0);if(d>1&&ab(ov-.5)<(b.ov||.022)){col[i]=X(O,BK,(x+y)&1?0:.3);if(d<4&&glint.length<300)glint.push(i)}}
// 3 liquids: pour, then settle by simulation; 4 falls
var QN=[],qt=new Uint8Array(N),LL=[];
function pour(x,y,qn,amt){var qi=QN.indexOf(qn);if(qi<0){qi=QN.length;QN.push(qn)}while(y<gh-1&&!m[(y+1)*gw+x])y++;
 for(var c=0;c<amt;c++){var X0=x+(c%7)-3,Y0=y-fl(c/7);if(X0<0||X0>=gw||Y0<0)break;var ii=Y0*gw+X0;if(!m[ii]){m[ii]=3;qt[ii]=qi;LL.push(ii)}}}
var FE=[];if(dm=='waterfall'){FE.push([gw>>1,2,2,'water']);pour(gw>>1,gh-4,'water',gw*2)}if(dm=='lava')pour(gw>>1,gh-4,'lava',gw*3);for(k=dm?0:R(1,3)*(b.f?1:0);k--;)for(var tr=0;tr<40;tr++){x=R(2,gw-4);y=R(1,gh-2);if(m[y*gw+x])continue;while(y>0&&!m[(y-1)*gw+x])y--;if(!y||(sky&&y<3))continue;i=y*gw+x;
 var sand=b.f.indexOf('s')>=0&&(b.f.indexOf('l')<0||r()<.5);if(sand){sandE.push({i:i,n:0,c:R(60,180)});break}
 var w=b.f.indexOf('w')>=0?R(2,3):R(1,2),y1=y;while(y1<gh&&!at(x,y1)&&!at(x+w-1,y1))y1++;if(y1-y<10)continue;var qn=b.q=='ice'?'water':b.q;FE.push([x,y,w,qn]);if(y1<gh)pour(x,y1-1,qn,R(40,90));break}
for(k=dm?0:2+fl(N/4000);k--;){x=R(4,gw-5);y=R(1,gh-2);if(!m[y*gw+x])pour(x,y,b.q2&&r()<.3?b.q2:b.q,R(20,70))}
for(var it=0;it<200;it++)for(j=LL.length-1;j>=0;j--){i=LL[j];x=i%gw;var bl=i+gw,to=-1;if(bl>=N){m[i]=0;LL.splice(j,1);continue}
 if(!m[bl])to=bl;else{var dx=r()<.5?-1:1;if(x+dx>=0&&x+dx<gw&&!m[bl+dx]&&!m[i+dx])to=bl+dx;else if(x+dx>=0&&x+dx<gw&&!m[i+dx])to=i+dx;else if(x-dx>=0&&x-dx<gw&&!m[i-dx])to=i-dx}
 if(to>=0){m[to]=3;qt[to]=qt[i];m[i]=0;LL[j]=to}}
for(j=0;j<LL.length;j++){i=LL[j];var qn=QN[qt[i]],Q=LQ[qn].map(C),up=i<gw?0:m[i-gw],up2=i<2*gw?0:m[i-2*gw];x=i%gw;y=(i-x)/gw;
 col[i]=up!=3?Q[1]:up2!=3?((x+y)&1?Q[1]:Q[0]):Q[0];liq.push(i,Q[2]);if(up!=3&&!up){if(qn!='ice')surf.push(i,Q[1],Q[2]);else col[i]=Q[2];if(HOT[qn]&&x%8==4)lights.push([x,y,7,Q[1]])}}
FE.forEach(function(f){var x=f[0],y=f[1],y1=y,Q=LQ[f[3]].map(C);while(y1<gh&&!at(x,y1)&&!at(x+f[2]-1,y1))y1++;falls.push([x,y,y1,f[2],Q]);if(HOT[f[3]])for(var j=y;j<y1;j+=8)lights.push([x,j,6,Q[1]])});
// 5 props
function fits(s,x0,y0){for(var a=0;a<s.length;a++)for(var c=0;c<s[a].length;c++)if(s[a][c]!='.'){var X0=x0+c,Y0=y0+a;if(X0<0||Y0<0||X0>=gw||Y0>=gh)return 0;var ii=Y0*gw+X0;if(m[ii]||pp[ii])return 0}return 1}
function put(ii,c){pc[ii]=c;pp[ii]=1}
var PO=['86e03a','4a9cff','ff7a22','c070ff'].map(C),pl=dm?[dm]:b.p.split(','),VC=C(b.v||'3aa030');
for(var placed=0,tg=dm?1:Math.max(12,fl(N/600)),k=tg*12;k--&&placed<tg;){var nm=pl[fl(r()*pl.length)],sp=SP[nm];x=dm?gw>>1:R(1,gw-2);y=dm?gh>>1:R(1,gh-2);if(m[y*gw+x]||!sp&&!/pipe|vine|ruin/.test(nm))continue;
 var up=sp?sp.a=='c':nm=='vine';if(nm=='pipe'){var x1=x;while(x1<gw-1&&!m[y*gw+x1]&&!m[(y+1)*gw+x1])x1++;if(x1-x<10)continue;for(j=x;j<x1;j++){put(y*gw+j,j%8==0?O:T[4]);put((y+1)*gw+j,j%8==0?O:T[2])}placed++;continue}
 if(up)while(y>0&&!m[(y-1)*gw+x])y--;else while(y<gh-1&&!m[(y+1)*gw+x])y++;if(y<=0||y>=gh-1||m[(up?y-1:y+1)*gw+x]==3)continue;
 if(nm=='vine'){var vl=R(4,16);for(j=0;j<vl&&y+j<gh&&!m[(y+j)*gw+x]&&!pp[(y+j)*gw+x];j++){put((y+j)*gw+x,VC);if(j%3==1&&x+(j&2?1:-1)>=0&&x+(j&2?1:-1)<gw&&!m[(y+j)*gw+x+(j&2?1:-1)])put((y+j)*gw+x+(j&2?1:-1),X(VC,WH,.3))}
  if(r()<.3&&j>2){put((y+j-1)*gw+x,O);lights.push([x,y+j-1,5,O])}placed++;continue}
 if(nm=='ruin'){var rw=R(6,14),rh=R(4,9);for(j=0;j<rw;j++){var ch=rh-R(0,3);for(var a=0;a<ch;a++){var X0=x-(rw>>1)+j,Y0=y-a;if(X0<0||X0>=gw||Y0<0||m[Y0*gw+X0]||pp[Y0*gw+X0])continue;var mo=a%3==2||(X0+(fl(a/3)%2)*3)%6==0;put(Y0*gw+X0,a==ch-1&&b.v?VC:mo?T[1]:X(T[3],WH,.18))}}placed++;continue}
 var s=sp.s,h=s.length,ww=s[0].length,x0=x-(ww>>1),y0=up?y:y-h+1;if(!fits(s,x0,y0))continue;var pv=PO[fl(r()*4)],lc=sp.o?O:nm=='potion'?pv:L,
 cm={C:L,c:X(L,WH,.5),D:X(L,BK,.45),E:O,e:X(O,WH,.5),H:X(O,BK,.45),O:O,L:L,P:pv,R:T[3],r:T[1]};
 for(a=0;a<h;a++)for(var c=0;c<ww;c++){var q=s[a][c];if(q=='.')continue;var ii=(y0+a)*gw+x0+c;put(ii,cm[q]||C(FX[q]));if(q=='F')flick.push(ii);if(sp.bl&&q=='L')blink.push(ii,cm[q])}
 placed++;if(sp.r)lights.push([x,up?y0+h:y0+1,sp.r,lc])}
if(b.s=='dunes'){var sx=fl(gw*.78),sy=fl(gh*.14);for(y=-3;y<=3;y++)for(x=-3;x<=3;x++)if(x*x+y*y<12&&!m[(sy+y)*gw+sx+x])put((sy+y)*gw+sx+x,C('fff8d0'));lights.push([sx,sy,16,C('fff0b0')])}
// 6 stepped light
var AM=[0,.12,.24,.38];lights.forEach(function(l){var lr=l[2],ci=LC.indexOf(l[3]);if(ci<0){ci=LC.length;LC.push(l[3])}if(ci>60)return;
 for(var yy=-lr;yy<=lr;yy++)for(var xx=-lr;xx<=lr;xx++){var X0=l[0]+xx,Y0=l[1]+yy;if(X0<0||Y0<0||X0>=gw||Y0>=gh)continue;var dd=Math.sqrt(xx*xx+yy*yy);if(dd>lr)continue;var v=dd<lr*.4?3:dd<lr*.7?2:1,ii=Y0*gw+X0;if(v>lv[ii]){lv[ii]=v;lk[ii]=ci}}});
// 7 background layers
var FA=new Uint8Array(P*gh),fp=new Uint32Array(Math.max(1,LC.length)*16);
for(y=0;y<gh;y++)for(x=0;x<P;x++){var f;if(sky){var t2=y/gh*4,bd=fl(t2);f=Math.min(2,bd);if(t2-bd>.85&&(x+y)&1)f=Math.min(2,bd+1);var cl=nz(x,y*2,16,P/16)-(y/gh)*.25;if(cl>.5||(cl>.47&&(x+y)&1))f=3}
 else{var fv=nz(x,y,16,P/16);f=fv>.56||(fv>.52&&(x+y)&1)?1:0}FA[y*P+x]=f}
for(k=0;k<LC.length*4||k<4;k++)for(j=0;j<4;j++)fp[k*4+j]=X(W[j]||W[1],LC[k>>2]||BK,AM[k&3]);
var NC=W[sky?4:2];for(y=0;y<gh;y++)for(x=0;x<gw;x++){i=y*gw+x;if(m[i])continue;
 near[i]=dm?0:sky?(b.s=='dunes'?y>gh*.4+Math.sin(x*.04)*gh*.05+(nz(x,9,20)-.5)*gh*.1:y>gh*.8+Math.sin(x*.05)*gh*.04)?1:0:nz(x*.6+500,y*.6+300,sz)>b.d+.03?1:0;
 if(b.s=='isles'&&y>gh*.9+Math.sin(x*.2)*1.5)near[i]=2}
// 8 compose base
for(i=0;i<N;i++){var a2=AM[lv[i]],lc2=LC[lk[i]]||BK;if(pp[i])base[i]=pc[i];else if(m[i])base[i]=X(col[i],lc2,a2*.6);else if(near[i])base[i]=X(near[i]==2?W[3]:NC,lc2,a2);else{base[i]=W[0];af.push(i)}}
af=Int32Array.from(af);
// 9 animation
function sp2(kn){var K=PK[kn],x,y,ii,tries=8;if(!K)return;var s=K[6];if(s=='L'&&!lights.length||s=='S'&&!surf.length)s='A';if(s=='Q'&&!liq.length)return;
 while(tries--){if(s=='L'){var l=lights[fl(ra()*lights.length)];x=l[0]+fl((ra()-.5)*l[2]);y=l[1]+fl((ra()-.5)*l[2])}else if(s=='S'){ii=surf[3*fl(ra()*surf.length/3)];x=ii%gw;y=fl(ii/gw)-1}
  else if(s=='Q'){ii=liq[2*fl(ra()*liq.length/2)];x=ii%gw;y=fl(ii/gw)}else{x=fl(ra()*gw);y=fl(ra()*(s=='T'?gh*.3:gh))}
  if(x<0||y<0||x>=gw||y>=gh)continue;ii=y*gw+x;if(s=='Q'?m[ii]!=3:m[ii])continue;
  var cs=K[0]?K[0].split(' ').map(C):[liq[2*fl(ra()*liq.length/2)+1]];ps.push({x:x,y:y,vx:K[1],vy:K[2],j:K[3],g:K[4],l:K[5]*(.5+ra()),c:cs[fl(ra()*cs.length)],k:kn,b:K[7],id:fl(ra()*99)});return}}
var PM=Math.max(10,fl(N/380*(b.pm||1))),xs=dm?(/lava|torch/.test(dm)?['ember']:[]):b.x.split(',');
function step(){fr++;var ox=fl(fr/14),i,j,x,y;buf.set(base);
 for(j=0;j<af.length;j++){i=af[j];if(m[i])continue;x=i%gw;y=(i-x)/gw;buf[i]=fp[(lk[i]*4+lv[i])*4+FA[y*P+(x+ox)%P]]}
 for(j=0;j<surf.length;j+=3){i=surf[j];x=i%gw;if(((x*3+fr)>>1)%6==0)buf[i]=surf[j+2]}
 for(j=0;j<falls.length;j++){var F=falls[j],Q=F[4];for(y=F[1];y<F[2];y++)for(var c=0;c<F[3];c++){i=y*gw+F[0]+c;if(m[i]||pp[i])continue;buf[i]=((y-fr*2+c*5)&3)==0?Q[2]:c==0&&F[3]>1?Q[0]:Q[1]}
  if(F[2]<gh&&ra()<.5)ps.push({x:F[0]+ra()*F[3],y:F[2]-1,vx:(ra()-.5)*.8,vy:-.7,j:.1,g:.14,l:8,c:Q[2],k:'splash'})}
 for(var st=0;st<2;st++){sandE.forEach(function(E){if(E.n<E.c&&!m[E.i]&&ra()<.7){m[E.i]=5;grains.push(E.i);E.n++}});
  for(j=grains.length-1;j>=0;j--){i=grains[j];var bl=i+gw;x=i%gw;if(bl>=N){m[i]=0;grains.splice(j,1);continue}
   if(!m[bl]){m[i]=0;m[bl]=5;grains[j]=bl;continue}var dx=ra()<.5?-1:1;if(x+dx<0||x+dx>=gw||m[bl+dx]||m[i+dx])dx=-dx;
   if(x+dx>=0&&x+dx<gw&&!m[bl+dx]&&!m[i+dx]){m[i]=0;m[bl+dx]=5;grains[j]=bl+dx;continue}m[i]=4;base[i]=sc[(i*7>>1)&1];grains.splice(j,1)}}
 for(j=0;j<grains.length;j++)buf[grains[j]]=sc[0];
 for(j=0;j<flick.length;j++)buf[flick[j]]=C(['ffd040','ff9020','fff0a0','ff6a10'][fl(ra()*4)]);
 for(j=0;j<blink.length;j+=2)if(((fr+blink[j])>>3)&1)buf[blink[j]]=X(blink[j+1],BK,.7);
 for(j=0;j<(b.ng?0:b.ov?1:2)&&glint.length;j++)buf[glint[fl(ra()*glint.length)]]=WH;
 if(ps.length<PM&&xs.length)for(j=0;j<2;j++)sp2(xs[fl(ra()*xs.length)]);
 for(j=ps.length-1;j>=0;j--){var p=ps[j];p.x+=p.vx+(ra()-.5)*p.j;p.y+=p.vy+(p.k=='snow'||p.k=='petal'?0:(ra()-.5)*p.j*.5);p.vy+=p.g;p.l--;x=fl(p.x);y=fl(p.y);i=y*gw+x;
  if(p.l<=0||x<0||y<0||x>=gw||y>=gh||(p.k=='bubble'?m[i]!=3:m[i]&&m[i]!=5)){ps.splice(j,1);continue}if(p.b&&((fr+p.id)>>2)%3==0)continue;buf[i]=p.c}
 return buf}
for(k=0;k<(o.warm==null?40:o.warm);k++)step();
return{w:gw,h:gh,buf:buf,step:step,biome:b,seed:seed}}
function draw(cv,o){o=o||{};if(cv._nw)cv._nw.stop();var cell=o.cell||3,fps=o.fps||12;cv.width=cv.clientWidth||cv.width;cv.height=cv.clientHeight||cv.height;var gw=Math.ceil(cv.width/cell),gh=Math.ceil(cv.height/cell),
 Wd=make(gw,gh,o),off=document.createElement('canvas'),run=1,last=0;off.width=gw;off.height=gh;
 var oc=off.getContext('2d'),id=oc.createImageData(gw,gh),u=new Uint32Array(id.data.buffer),ctx=cv.getContext('2d');
 function paint(){Wd.step();u.set(Wd.buf);oc.putImageData(id,0,0);ctx.imageSmoothingEnabled=false;ctx.drawImage(off,0,0,gw*cell,gh*cell)}
 paint();cv.dataset.seed=Wd.seed;cv.dataset.biome=Wd.biome.n;
 var rm=G.matchMedia&&G.matchMedia('(prefers-reduced-motion: reduce)').matches;
 if(!rm)(function lp(t){if(!run)return;if(t-last>=1000/fps){last=t;paint()}requestAnimationFrame(lp)})(0);
 return cv._nw={stop:function(){run=0},seed:Wd.seed,biome:Wd.biome.n}}
function info(seed,bi){var b=pick(bi,M(S(seed)));return{seed:S(seed),key:b.k,name:b.n,light:'#'+b.l,materials:b.m,props:b.p}}
G.NoitaWorld={draw:draw,make:make,info:info,seed:S,biomes:B.map(function(b){return{key:b.k,name:b.n,ramp:b.t,wall:b.w,ore:b.o,light:b.l,liquid:b.q,materials:b.m,props:b.p}})};
})(typeof window!='undefined'?window:globalThis);
