#include "gates.hpp"
using namespace gates;
using Clock=chrono::steady_clock;
int main(int ac,char **av){
 auto start=Clock::now();
 int w=atoi(av[1]),d=atoi(av[2]),upper=atoi(av[3]),limit=atoi(av[4]),flex=ac>5?atoi(av[5]):0,kcap=ac>6?atoi(av[6]):13,base=ac>7?atoi(av[7]):0;
 Config g(5-w,4,-d);
 Solver s(limit);
 if(!upper)g.area&=~all(0,2,2,2);
 g.strict=!(flex&1);g.lock=flex&128;g.regular=flex&256; if(flex&512)g.area&=~all(0,2,2,2);
 if(flex&2)g.ban=0;
 if(flex&4)g.hold=false;
 int lo=g.left;
 State q0;long long tried=0,success=0,filtered=0;
 unordered_map<string,int> counts;
 vector<pair<int,string>> slots;
 auto set=[&](int i,int j,string v){slots.emplace_back(at(i,j),v);};
 // enumerate static banks for rows 0 and 1. New lower transports can move a piston.
 if(w==7){set(-2,1,".>");set(-2,0,".>");}
 set(4,1,"<");set(4,0,base==0?"<":"<.");
 if(upper){
  set(3,3,".v");set(-1,3,".v");
  set(3,2,".vQ");set(-1,2,".vQ");
 }
 set(3,1,base==0?"Q":"Q.<");set(3,0,base==0?"Q":"Q.<^");
 set(-1,1,w==7?"Q.>":".>");set(-1,0,w==7?"Q.>":".>");
 if(flex&8){
  set(0,-1,"Q.>^");set(1,-1,"Q.^<>");set(2,-1,"Q.^<");
 }else{
  set(0,-1,"Q");set(1,-1,"Q");set(2,-1,"Q");
 }
 set(-1,-1,w==7?"Q.>^":".>^Q");
 set(3,-1,"Q.<^");
 int fs=slots.size();
 if(w==7)set(-2,-1,".>");
 set(4,-1,".<");
 vector<pair<int,int>> col;
 for(int i=-1;i<=3;i++)col.emplace_back(at(i,-2),i);
 State row;
 auto submit=[&](State q){
  if(pop(q.p)>kcap)return;
  if(q.q&b(3,-1)&&!((q.p&b(4,-1))||(q.p&b(3,-2))))return;
  if(q.q&b(-1,-1)&&!(q.p&b(-1,-2)) &&!(w==7&&(q.p&b(-2,-1))))return;
  // If both lower pockets inaccessible the top must use a foreign trigger.
  if((flex&1024)&& ((q.p&b(4,-1))&&(q.p&b(lo,-1)))&&(q.p&b(4,0))&&(q.p&b(4,1))&&(q.p&b(lo,0))&&(q.p&b(lo,1)))return;
  if((flex&16)&& (q.p&b(4,-1))&&(q.p&b(lo,-1)))return;
  if((flex&32)&& (q.p&b(4,-1)))return;
  if((flex&64)&& (q.p&b(-1,-1)))return;
  ++tried;L clo,op;
  if(!s.find(g,q,limit,21,clo,op))return;
  U used=0,saved=0;int nm=0,mc=0;
  for(auto &ls:{clo,op})for(auto &m:ls){
   used|=bit(m.i);
   if(q.tile(m.i)!=syms[m.k])nm++;
   if(m.s==2)mc++;
   if(y(m.i)>=0&&y(m.i)<=1&&x(m.i)==4)saved|=bit(m.i);
  }
  if(pop(used)<pop(q.p)-1){filtered++;return;}
  ++success;
  cout<<clo.size()+op.size()<<" "<<pop(q.p)<<" "<<nm<<" "<<mc<<" "<<g.show(q)<<" "<<text(clo)<<" "<<text(op)<<"\n";
 };
 auto gen=[&](auto&self,int ix,State q)->void{
  if(ix==(int)col.size()){submit(q);return;}
  auto [i,u]=col[ix];
  int cnt=d==2?2:3;
  if(!(q.q&bit(i+B)) && !(q.p&bit(i+B)))cnt=2;
  for(int k=0;k<cnt;k++){
   if(k>0)q.put(i-(k-1)*B,'^');
   self(self,ix+1,q);
  }
 };
 auto fill=[&](auto&self,int ix,State q)->void{
  if(pop(q.q)>6||pop(q.p)>kcap)return;
  if(ix==fs&&pop(q.q)!=6)return;
  if(ix==(int)slots.size()){
   for(int i:{-1,3}){
    if(q.p&b(i,3)&&!(q.q&b(i,2)))return;
    if(q.p&b(i,2)&&(q.p&b(i,3)))return;
    if(!base&&q.q&b(i,2)&&!(q.p&b(i,3)))return;
   }
   if(!base&&w==7&&!(q.p&b(-2,0))&&!(q.p&b(-2,1)))return;
   gen(gen,0,q);return;
  }
  auto &[i,choices]=slots[ix];
  for(auto c:choices){q.put(i,c);self(self,ix+1,q);}
 };
 fill(fill,0,q0);
 cerr<<"tried "<<tried<<" work "<<success<<" filter "<<filtered<<" cut "<<s.limitHit<<" states "<<s.total<<" sec "<<chrono::duration<double>(Clock::now()-start).count()<<"\n";
}
