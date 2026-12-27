// Relaxed pure geometry diagnostic. Normalise away extended heads. An
// independent operation can push without pulling back, push a chain while
// retrieving its near end, or pull the object two ahead into a free slot.
// No redstone, schedules, or claims of in-game realizability.
#include <bits/stdc++.h>
using namespace std;
using U=uint64_t;
inline U b(int i){return U(1)<<i;}
inline int first(U v){return countr_zero(v);}
inline bool has(string_view s,char c){return s.find(c)!=string_view::npos;}
inline U shift(U v,int x){return x>=0?v<<x:v>>-x;}
struct Board{
 U q=0,p=0,o=0,lo=0,hi=0,plain=0;
 bool operator==(const Board&t)const=default;
 int dir(int k)const{return int((lo>>k)&1)+2*int((hi>>k)&1);}
 U occ()const{return q|p|o;}
 Board move(U mask,int d)const{
   auto f=[&](U v){return (v&~mask)|shift(v&mask,d);};
   return {f(q),f(p),f(o),f(lo),f(hi),f(plain)};
 }
};
struct Shape{
 int w,h,n,x,y,closed,control;
 U imm=0,hole=0;
 Board start;
 int delta[4];
 string a;
 Shape(string tag){
   int style,X,Y,Z,g,r;
   istringstream in(tag);
   in>>x>>y>>closed>>style>>X>>Y>>Z>>g>>r>>a;
   w=a.find('/');erase(a,'/');n=a.size();h=n/w;assert(n<64&&w*h==n);
   control=(Z==0&&X>=x&&X<x+w&&Y<=y&&Y>y-h)?(y-Y)*w+X-x:-1;
   delta[0]=1;delta[1]=-1;delta[2]=w;delta[3]=-w;
   for(int j=0;j<n;j++){
     char c=a[j];U bit=b(j);
     int X=x+j%w,Y=y-j/w;
     if(X>=0&&X<3&&Y>=0&&Y<3)hole|=bit;
     if(control==j){imm|=bit;continue;}
     if(has("Q#",c)){start.q|=bit;continue;}
     if(has(".xyop,",c))continue;
     if(has("<>^vNBcCGLT_*$@P:i%zf",c)){start.o|=bit;continue;}
     if(!has("rjRlhWdeDugU",c)){imm|=bit;continue;}
     int d=has("rjR",c)?0:has("lhW",c)?1:has("deD",c)?2:3;
     start.p|=bit;if(d&1)start.lo|=bit;if(d&2)start.hi|=bit;
     if(has("RWDU",c))start.plain|=bit;
   }
   assert(popcount(hole)==9);
 }
 bool ok(int i,int d)const{return i>=0&&i<n&&abs(i%w-(i-d)%w)<=1&&!(imm&b(i));}
 template<typename F>void edges(const Board&s,F go)const{
   U occ=s.occ();
   for(U v=s.p;v;v&=v-1){
      int j=first(v),k=s.dir(j),d=delta[k],a=j+d,z=j+2*d;
      if(!ok(a,d)||!ok(z,d))continue;
      bool sticky=!(s.plain&b(j));
      if(!(b(a)&occ)){
         if(sticky&&(b(z)&occ))go(s.move(b(z),-d),j*16+k*4);
         continue;
      }
      U m=b(a);
      while(ok(z,d)&&(b(z)&occ)){m|=b(z);z+=d;}
      if(!ok(z,d)||popcount(m)>12)continue;
      go(s.move(m,d),j*16+k*4+1);
      if(sticky&&popcount(m)>1)go(s.move(m^b(a),d),j*16+k*4+2);
   }
 }
 string action(int code)const{
    int j=code/16,d=code/4%4;
    return to_string(x+j%w)+","+to_string(y-j/w)+string(1,"rldu"[d])+string(1,"-+~"[code%4]);
 }
 int loss(const Board&s)const{return closed?popcount(s.occ()&hole):9-popcount(s.q&hole);}
};
struct Hash{
 size_t operator()(const Board&s)const{
   U a=s.q*0x9fb21c651e98df25ULL^s.p*0xae973a12a3998131ULL^s.o*0xb9ebd4e392bef833ULL^s.lo*0x857abec8b7c39991ULL^s.hi*0x972cbc91ec384915ULL^s.plain*0xea121fd390ba9113ULL;
   return (a>>32)^a;
 }
};
struct Node{int pred=-1,pa=-1,fd=0,next=-1,na=-1,bd=-1,last=-1;};
struct Back{int link,src,act;};
void analyze(Shape &g,int lim){
 vector<Node> info(1);vector<Board> pos={g.start};vector<Back> back;
 unordered_map<Board,int,Hash> memo;memo.emplace(g.start,0);
 bool capped=false;int iter=0;
 int best=10,reach=0;
 for(int j=0;j<int(pos.size());j++){
    Board s=pos[j];int depth=info[j].fd;iter++;
    int z=g.loss(s);best=min(best,z);if(!z)reach++;
    g.edges(s,[&](const Board&u,int code){
       auto it=memo.find(u);int k;
       if(it==memo.end()){
          if(int(pos.size())>=lim){capped=true;return;}
          k=pos.size();memo.emplace(u,k);
          info.push_back({j,code,depth+1});pos.push_back(u);
       }else k=it->second;
       back.push_back({info[k].last,j,code});info[k].last=back.size()-1;
    });
 }
 int loss=10,bt=INT_MAX,id=0,ret=0;
 vector<int> rq={0};info[0].bd=0;
 for(int j=0;j<int(rq.size());j++){
    int i=rq[j],v=g.loss(pos[i]);if(v==0)ret++;
    int len=info[i].fd+info[i].bd;
    if(v<loss||(v==loss&&len<bt)){loss=v;bt=len;id=i;}
    for(int p=info[i].last;p>=0;p=back[p].link){
       auto &r=back[p];Node &next=info[r.src];if(next.bd!=-1)continue;
       next.next=i;next.bd=info[i].bd+1;next.na=r.act;rq.push_back(r.src);
    }
 }
 vector<int> f;
 for(int j=id;j;j=info[j].pred)f.push_back(info[j].pa);
 reverse(f.begin(),f.end());
 cout<<int(capped)<<' '<<pos.size()<<' '<<rq.size()<<' '<<reach<<' '<<ret<<' '<<best<<' '<<loss<<' '<<bt<<" A";
 for(int u:f)cout<<" "<<g.action(u);
 cout<<" B";for(int j=id;j;j=info[j].next)cout<<" "<<g.action(info[j].na);
 cout<<'\n';
}
int main(int argc,char**argv){
 ios::sync_with_stdio(false);cin.tie(nullptr);int lim=argc>1?stoi(argv[1]):100000;
 string line;
 while(getline(cin,line)){Shape g(line);analyze(g,lim);}
}
