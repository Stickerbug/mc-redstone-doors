// Bottom chamber: only 18 moving cells. Distinguish movable control blocks
// from the quartz. Observer handoffs may plug otherwise inaccessible positions.
#include "gates.hpp"
using namespace gates;
using Clock=chrono::steady_clock;
using Mask=uint32_t;
constexpr int N=28;
constexpr int k(int a,int b){return (b+3)*6+a+1;}
constexpr int px(int j){return j%6-1;}
constexpr int py(int j){return j/6-3;}
constexpr Mask mb(int i){return Mask(1)<<i;}
constexpr Mask face=mb(k(0,0))|mb(k(1,0))|mb(k(1,1));
constexpr Mask bottom=mb(k(0,-1))|mb(k(1,-1))|mb(k(2,-1));
constexpr Mask slots=mb(18)-1;
constexpr Mask ring=slots | face;
constexpr Mask upper=mb(k(-1,0))|mb(k(4,0))|mb(k(3,0))|mb(k(2,0));
const int delta[]={1,-1,6,-6};
int nexts[32][4];
inline int at2(int p,int d){return nexts[p][d];}
inline Mask mov(Mask g,int d){return d>0?g<<d:g>>-d;}
struct S{
 Mask q=0,e=0,w=0,u=0,t=0;
 Mask occ()const{return q|e|w|u|t;}
 Mask motors()const{return e|w|u;}
 bool operator==(const S&o)const{return q==o.q&&e==o.e&&w==o.w&&u==o.u&&t==o.t;}
 inline U key()const{
  U h=q*0x8aa66d2c7ddf743fULL^e*0x842b58e76be285a7ULL^w*0x9e3779b97f4a7c15ULL^u*0x35210a541dd952caULL^t*0x324ea2b86727267aULL;
  return h^(h>>29)^(h>>43);
 }
 void add(int j,char v){
  auto r=mb(j);e&=~r;w&=~r;u&=~r;t&=~r;q&=~r;
  if(v=='>')e|=r;if(v=='<')w|=r;if(v=='^')u|=r;if(v=='o')t|=r;if(v=='Q')q|=r;
 }
 char c(int j)const{
  auto r=mb(j);return (e&r?'>':w&r?'<':u&r?'^':q&r?'Q':t&r?'o':'.');
 }
 string show()const{
  string txt;
  for(int h=-1;h>=-3;--h){if(h< -1)txt+='/';for(int x=-1;x<=4;++x)txt+=c(k(x,h));}
  return txt;
 }
};
struct Step{int j,d,a;Mask m;S st;};
struct Route{
 vector<Step> path;
 void show(){
  for(auto&r:path){cout<<'('<<px(r.j)<<','<<py(r.j)<<syms[r.d]<<"+-~"[r.a]<<')';}
 }
};
struct Solver2{
 int limit;
 struct Node{S s;int from;Step step; int dep;};
 vector<Node> que;
 int mask,stamp=0;
 vector<int> records,visited;
 unsigned long total=0,skip=0;
 int flags;
 Solver2(int lim,int f):limit(lim),flags(f){
  que.resize(lim+32);int h=64;while(h<lim*2)h+=h;mask=h-1;visited.resize(h);records.resize(h);
 }
 Mask sources(const S&z,int j)const{
  Mask possible=(slots|mb(k(-1,0)))&~(z.motors()|z.q);
  // Ring air does not supply power. The two side watches may feed below.
  Mask res=0;
  for(int m:{j,j+6})for(int d=0;d<4;d++){
   if(m==j+6&&d==3)continue;
   if(m==j&&d==2&&(z.u&mb(j)))continue;
   int r=at2(m,d);if(r<0||r==j)continue;
   if(possible&mb(r))res|=mb(r);
   if(z.q&mb(r)){
    for(int e=0;e<4;++e){
     int a=at2(r,e);
     if(a<0||!(possible&mb(a)))continue;
     if(!(z.t&mb(a))&&at2(a,e)<0)continue; // e.g. no observer pointing outwards at boundary
     res|=mb(a);
    }
   }
  }
  return res;
 }
 template<typename F>
 void expand(const S&z,F output){
  Mask occ=z.occ();
  for(Mask a=z.motors();a;a&=a-1){
   int i=first(a),d=z.e&mb(i)?0:z.w&mb(i)?1:2;
   int v=at2(i,d);if(v<0||!(ring&mb(v)))continue;
   int v2=at2(v,d);if(v2<0||!(ring&mb(v2)))continue;
   int stride=delta[d];
   Mask part=0;
   bool push=occ&mb(v);
   if(push){
    int m=v;
    while(m>=0&&occ&mb(m)){part|=mb(m);m=at2(m,d);}
    if(m<0||!(ring&mb(m)))continue;
   }else{
    if(!(occ&mb(v2)))continue;
    part=mb(v2);stride=-stride;
   }
   if((flags&1)&&!sources(z,i))continue;
   auto send=[&](int ty){
    auto transfer=[&](Mask u){return(u&~part)|mov(u&part,stride);};
    S g{transfer(z.q),transfer(z.e),transfer(z.w),transfer(z.u),transfer(z.t)};
    if((g.motors()|g.t)&face)return;
    if((flags&2)&&g.q&~(bottom|face))return;
    output(g,Step{i,d,ty,part,z});
   };
   send(!push);
   if(push&&(part&(part-1))&&!(flags&4)){part&=~mb(v);send(2);}
  }
 }
 bool go(S start,S target,Route &path,int depth){
   stamp++;int cnt=1;que[0].s=start;que[0].dep=0;
   int h=start.key()&mask;records[h]=0;visited[h]=stamp;
   for(int j=0;j<cnt&&cnt<limit;j++){
    auto&z=que[j];if(z.dep>=depth)break;int key=0;
    expand(z.s,[&](S t,Step step){
     if(key)return;
     int h=t.key()&mask;
     while(visited[h]==stamp){
      if(que[records[h]].s==t)return;
      h=(h+1)&mask;
     }
     records[h]=cnt;visited[h]=stamp;que[cnt]={t,j,step,z.dep+1};
     if(t==target)key=cnt;
     ++cnt;
    });
    if(key){
     path.path.clear();total+=cnt;
     while(key){path.path.push_back(que[key].step);key=que[key].from;}
     reverse(path.path.begin(),path.path.end());return true;
    }
   }
   total+=cnt;if(cnt>=limit)skip++;return false;
 }
};
int main(int ac,char**av){
 auto t=Clock::now();for(int i=0;i<32;i++)for(int d=0;d<4;d++){
  int x=i+delta[d];nexts[i][d]=(x<0||x>=32||(d<2&&x/6!=i/6))?-1:x;
 }
 int limit=atoi(av[1]),flags=atoi(av[2]),mc=atoi(av[3]),mo=atoi(av[4]),order=atoi(av[5]);
 Solver2 res(limit,flags);long long tried=0,unit=0,act=0,hit=0;Route a,b;
 vector<string> opts={"..>","...Q","...Q","...Q",".<o",".<",".>","^o.","^o.","^o.","<o.","<.",".>","^o.","^o.","^o.","<o.","<."};
 S empty{};empty.q=bottom;
 for(int i=0;i<3;i++)opts[i+1]="Q";
 opts[0]=".>";
 if(order==1){opts[5]=".";opts[0]=".";}
 if(order==2){opts[0]=">";opts[5]=".";}
 if(order==3){opts[4]="o";opts[5]="<";}
 if(order==4){opts[0]=".>";opts[4]=".<";opts[5]=".";opts[10]="<o^.";opts[16]="<o^.";}
 auto rec=[&](auto &self,S q,int s,int n,int o)->void{
  if(n>mc||o>mo)return;
  if(s==18){
   if(n<3||!q.u||(!((q.u&mb(k(1,-2)))&&(q.u&mb(k(1,-3))))&&!(q.e|q.w)))return;
   if((flags&16)&&!(q.occ()&mb(k(1,-2))))return;
   if(flags&32){
    if((q.occ()&mb(k(4,-1)))&&(q.occ()&mb(k(-1,-1))))return;
    if(q.t&mb(k(0,-2))&&!(q.e&mb(k(-1,-2))))return;
   }
   S g=q;g.q=face;tried++;
   if(!res.go(g,q,a,15))return;
   unit++;
   if(!res.go(q,g,b,12))return;
   act++;
   Mask used=0,moved=0,touched=0;
   for(auto*ls:{&a,&b})for(auto&op:ls->path){
    used|=mb(op.j);moved|=op.m;touched|=op.st.occ();
   }
   if(((q.motors()|q.t)&~(used|moved))!=0)return;
   if(flags&8) for(auto*ls:{&a,&b})for(auto&op:ls->path){
     Mask m=res.sources(op.st,op.j);
     m&=(~touched|op.st.t);
     if(!m)return;
   }
   hit++;
   cout<<n<<" "<<o<<" "<<a.path.size()+b.path.size()<<" "<<q.show()<<" ";
   b.show();cout<<' ';a.show();cout<<"\n";
   return;
  }
  for(char c:opts[s]){
   S z=q;z.add(k((s%6)-1,-1-s/6),c);
   self(self,z,s+1,n+(c=='>'||c=='<'||c=='^'),o+(c=='o'));
  }
 };
 rec(rec,empty,0,0,0);
 cerr<<tried<<" open "<<unit<<" bidir "<<act<<" pass "<<hit<<" states "<<res.total<<" truncated "<<res.skip<<" sec "<<chrono::duration<double>(Clock::now()-t).count()<<"\n";
}
