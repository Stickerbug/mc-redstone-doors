// Search for a reversible path for the three middle quartz blocks in 9x6.
// The side banks are constraints. Electrical feasibility is tested separately.
#include "gates.hpp"
using namespace gates;
using Clock=chrono::steady_clock;
using Mask=uint64_t;
constexpr int N=54;
constexpr int k(int a,int b){return (b+1)*9+a+3;}
constexpr int px(int j){return j%9-3;}
constexpr int py(int j){return j/9-1;}
constexpr Mask mb(int i){return Mask(1)<<i;}
constexpr Mask face=mb(k(1,1))|mb(k(1,0))|mb(k(1,2));
constexpr Mask top=((Mask(1)<<18)-1)<<(9*4);
constexpr Mask base=((Mask(1)<<9)-1);
constexpr Mask bottom=top|base;
Mask slots=bottom;
Mask ring=slots|face;
const int delta[]={1,-1,9,-9};
int nexts[64][4];
inline int at2(int p,int d){return nexts[p][d];}
inline Mask mov(Mask g,int d){return d>0?g<<d:g>>-d;}
struct S{
 Mask q=0,e=0,w=0,u=0,t=0,d=0;
 Mask occ()const{return q|e|w|u|t|d;}
 Mask motors()const{return e|w|u|d;}
 bool operator==(const S&o)const{return q==o.q&&e==o.e&&w==o.w&&u==o.u&&t==o.t&&d==o.d;}
 inline U key()const{
  U h=d*0xfab7ca193497ce3bULL^q*0x8aa66d2c7ddf743fULL^e*0x842b58e76be285a7ULL^w*0x9e3779b97f4a7c15ULL^u*0x35210a541dd952caULL^t*0x324ea2b86727267aULL;
  return h^(h>>29)^(h>>43);
 }
 void add(int j,char v){
  auto r=mb(j);e&=~r;w&=~r;u&=~r;t&=~r;d&=~r;q&=~r;
  if(v=='>')e|=r;if(v=='<')w|=r;if(v=='^')u|=r;if(v=='o')t|=r;if(v=='Q')q|=r;if(v=='v')d|=r;
 }
 char c(int j)const{
  auto r=mb(j);return (e&r?'>':w&r?'<':u&r?'^':q&r?'Q':t&r?'o':d&r?'v':'.');
 }
 string show()const{
  string txt;
  for(int h=4;h>=-1;--h){if(h<4)txt+='/';for(int x=-3;x<=5;++x)txt+=c(k(x,h));}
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
  Mask possible=(slots|mb(k(3,2))|mb(k(-1,2))|mb(k(4,2))|mb(k(-2,2)))&~(z.motors()|z.q);
  // Ring air does not supply power. The two side watches may feed below.
  Mask res=0;
  for(int m:{j,j+9})for(int d=0;d<4;d++){
   if(m==j+9&&d==3)continue;
   if(m>=54)continue; if(m==j&&d==2&&(z.u&mb(j)))continue;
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
   int i=first(a),d=z.e&mb(i)?0:z.w&mb(i)?1:z.u&mb(i)?2:3;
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
    S g{transfer(z.q),transfer(z.e),transfer(z.w),transfer(z.u),transfer(z.t),transfer(z.d)};
    if((flags&16)&&(g.motors()|g.t)&face)return;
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
 auto t=Clock::now();for(int i=0;i<N;i++)for(int d=0;d<4;d++){
  int x=i+delta[d];nexts[i][d]=(x<0||x>=N||(d<2&&x/9!=i/9))?-1:x;
 }

 int limit=atoi(av[1]),flags=atoi(av[2]),mc=atoi(av[3]),mo=atoi(av[4]),kind=atoi(av[5]);
 Solver2 res(limit,flags);long long tried=0,unit=0,act=0,hit=0;Route a,b;
 vector<pair<int,string>> opts;
 auto o=[&](int x,int y,string s){opts.push_back({k(x,y),s});};
 if(kind&16){slots&=~(mb(k(-3,-1))|mb(k(-3,3))|mb(k(-3,4)));ring=slots|face;}
 int fixed=0;
 o(1,3,"Q.");o(0,3,"Q.v");o(2,3,"Q.v");o(-1,3,"Q.>");o(3,3,"Q.<");
 o(1,-1,".^");
 if(kind&1){o(-2,3,"Q.>");o(4,3,"Q.<");}
 if(kind&2){o(0,-1,".Q>");o(2,-1,".Q<");}
 if(!(kind&1)){o(-2,3,".>");o(4,3,".<");}
 int nQ=opts.size();
 o(1,4,"v");
 o(0,4,".v");o(2,4,".v");
 if(kind&4){o(-1,4,".v");o(3,4,".v");}
 if(!(kind&16))o(-3,3,".>");
 o(5,3,".<");
 if(kind&2){o(-1,-1,".>");o(3,-1,".<");}
 if(kind&8){o(-2,4,".v");o(4,4,".v");o(-2,-1,".>");o(4,-1,".<");}
 auto rec=[&](auto &self,S q,int s,int n,int o)->void{
  if(n>mc||o>mo||pop(q.q)>3||s>=nQ&&pop(q.q)!=3)return;
  if(s==opts.size()){
   if(n<4)return;
   if(!(q.w&top)||!(q.e&top))return;
   if(!(q.d&(mb(k(0,3))|mb(k(1,3))|mb(k(2,3))|mb(k(-1,3))|mb(k(3,3))|mb(k(-1,4))|mb(k(3,4))|mb(k(0,4))|mb(k(2,4)))))return;
   S g=q;g.q=face;tried++;
   if(!res.go(g,q,a,23))return;
   unit++;if(!res.go(q,g,b,20))return;act++;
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
   b.show();cout<<' ';a.show();cout<<" "<<hex<<(slots&~touched)<<dec<<"\n";
   return;
  }
  auto [id,key]=opts[s];
  for(char c:key){
   S z=q;z.add(id,c);
   self(self,z,s+1,n+(c=='>'||c=='<'||c=='^'||c=='v'),o+(c=='o'));
  }
 };
 rec(rec,S{},0,0,0);
 cerr<<tried<<" open "<<unit<<" bidir "<<act<<" pass "<<hit<<" states "<<res.total<<" truncated "<<res.skip<<" sec "<<chrono::duration<double>(Clock::now()-t).count()<<endl;
}
