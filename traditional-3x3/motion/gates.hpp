#pragma once
#include <algorithm>
#include <array>
#include <vector>
#include <cassert>
#include <bit>
#include <iostream>
#include <tuple>
#include <string>
#include <chrono>
#include <sstream>
#include <cstdint>
#include <cmath>
#include <unordered_map>
#include <functional>
#include <fstream>
using namespace std;
namespace gates{
using U=uint64_t;
constexpr int B=8, n=64;  // x=-2..5, y=-4..3
constexpr int at(int x,int y){return x+2+B*(y+4);}
constexpr int x(int i){return int(i%B)-2;}
constexpr int y(int i){return int(i/B)-4;}
constexpr U bit(int i){return U(1)<<i;}
constexpr U b(int x,int y){return bit(at(x,y));}
constexpr U all(int x0,int x1,int y0,int y1){
 U s=0;
 for(int j=y0;j<=y1;j++)for(int i=x0;i<=x1;i++)s|=b(i,j);
 return s;
}
constexpr U goal=all(0,2,0,1);
constexpr U door=all(0,2,0,2);
constexpr U roof=all(0,2,3,3);
constexpr int dirs[4]={1,-1,B,-B};
const string syms="><^v";
constexpr int first(U s){return countr_zero(s);}
constexpr int pop(U s){return popcount(s);}
inline U slide(U u,int d){return d<0?u>>-d:u<<d;}
struct State{
 // q=stone, p=pistons; west & vertical bit codes
 U q=0,p=0,a=0,b=0;
 bool operator==(const State&t)const{return q==t.q&&p==t.p&&a==t.a&&b==t.b;}
 int kind(int i)const{return (a>>i&1)+((b>>i&1)<<1);}
 inline char tile(int i)const{
  return (q&bit(i))?'Q': (p&bit(i))?syms[kind(i)]:'.';
 }
 void put(int i,char v){
  U m=bit(i);
  q&=~m;p&=~m;a&=~m;b&=~m;
  if(v=='Q')q|=m;
  int k=syms.find(v);
  if(k>=0){
   p|=m;if(k&1)a|=m;if(k&2)b|=m;
  }
 }
 U hash()const{
  U h= q*0xdaa66d2c7ddf743fLL ^ p*0x842b58e76be285a7LL ^ a*0xb5297a4d70942ad3LL ^ b*0x9e3779b97f4a7c15LL;
  h=(h^(h>>33))*0x369dea0f31a53f85LL;
  return h^(h>>31);
 }
};
struct Move{
 int8_t i,k,s; // 0 pull, 1 short push, 2 shift multiple while retrieving front
 bool operator==(const Move&o)const{return i==o.i&&s==o.s&&k==o.k;}
 string str()const{return "("+to_string(x(i))+","+to_string(y(i))+syms[k]+(s==1?"+":s==0?"-":"~")+")";}
};
using L=vector<Move>;
string text(const L&ls){string s;for(auto m:ls)s+=m.str();return s;}
struct Config{
 U area,walk,ban=0,fixed=0;
 int left,right,bottom,top;
 bool hold=true,strict=true,regular=false,lock=false;
 Config(int l,int r,int d,int t=3):left(l),right(r),bottom(d),top(t){
  area=all(l,r,d,t)&~roof;
  walk=area&~door;
  ban=door;
 }
 string show(const State&s)const{
  string out;
  for(int j=top;j>=bottom;j--){
   if(j<top)out+="/";
   for(int i=left;i<=right;i++){
    int k=at(i,j);out+=area&bit(k)?s.tile(k):'#';
   }
  }
  return out;
 }
 State read(string a)const{
  State s;int i=left,j=top;
  for(auto c:a){
   if(c=='/'){j--;i=left;continue;}
   s.put(at(i,j),c);i++;
  }
  return s;
 }
 bool feasible(const State&g)const{
  return (g.q&~area)==0&&(g.p&~area)==0;
 }
 inline bool ok(int i,int d)const{
  return (unsigned)i<64 && (area&bit(i)) && (d!=1||i%8!=0)&&(d!=-1||i%8!=7);
 }
 template<class F>
 inline void expand(const State&u,F f)const{
  U occ=u.q|u.p;
  for(U v=u.p&~ban;v;v&=v-1){
   int i=first(v),k=u.kind(i),d=dirs[k],j=i+d;
   if(!ok(j,d)||!ok(j+d,d)) continue;
   int dist=0;U move=0;
   if(!(occ&bit(j))){
    if(!(occ&bit(j+d)))continue;
    move=bit(j+d);d=-d;
   }else{
    int z=j;
    while(ok(z,d)&&(occ&bit(z))){
     move|=bit(z);z+=d;dist++;
    }
    if(!ok(z,d))continue;
   }
   if(move&fixed)continue;
   if(regular&&(move&u.p)){
    U perpendicular=(k>=2?~u.b:u.b);
    // Guard upper moving sideways except for specifically carried pistons.
    if((move&u.p&perpendicular)&~all(-1,3,0,1))continue;
    if((move&u.p&~perpendicular)&(k%2?~u.a:u.a))continue;
    if(pop(move&u.p)>1)continue;
   }
   auto transfer=[&](int act){
    State a;
    auto rel=[&](U g){return(g&~move)|slide(g&move,d);};
    a.q=rel(u.q);
    a.p=rel(u.p);
    a.a=rel(u.a);a.b=rel(u.b);
    if(strict&&(a.p&door))return;
    f(a,Move{int8_t(i),int8_t(k),int8_t(act)});
   };
   transfer(!!dist);
   if(dist>1&&hold){move&=~bit(j);transfer(2);}
  }
 }
};
struct Solver{
 int mask=0,iter=0;vector<int> stamps,indices;
 struct Node{State s; int prev; Move m; int16_t depth;};
 vector<Node> queue;
 long long total=0,limitHit=0;
 Solver(int limit=65536){init(limit);}
 void init(int limit){
  int n=128;while(n<limit*2)n*=2;
  mask=n-1;stamps.assign(n,0);indices.assign(n,0);queue.resize(limit+32);iter=0;
 }
 template<class Test>
 int go(const Config&g,const State&start,int lim,int maxD,Test test,L&recipe){
  if(lim+32>int(queue.size()))init(lim);
  ++iter;
  int size=1;
  queue[0]=Node{start,-1,{},0};
  int h=start.hash()&mask;stamps[h]=iter;indices[h]=0;
  for(int ix=0;ix<size&&size<lim;++ix){
   auto &cur=queue[ix];if(cur.depth>=maxD)break;
   int hit=-1;
   g.expand(cur.s,[&](const State&t,Move op){
    if(hit>=0||size>=lim)return;
    int h=t.hash()&mask;
    while(stamps[h]==iter){
     if(queue[indices[h]].s==t)return;
     h=(h+1)&mask;
    }
    stamps[h]=iter;indices[h]=size;
    queue[size]=Node{t,ix,op,int16_t(cur.depth+1)};
    if(test(t))hit=size;
    ++size;
   });
   if(hit>=0){
    recipe.clear();
    while(hit){auto &c=queue[hit];recipe.push_back(c.m);hit=c.prev;}
    reverse(recipe.begin(),recipe.end());total+=size;
    return 1;
   }
  }
  total+=size;
  if(size>=lim){limitHit++;return -1;}
  return 0;
 }
 bool find(const Config&g,const State&opened,int lim,int maxD,L&close,L&open){
  State mid;
  if(go(g,opened,lim,maxD,[&](const State&t){
    if(t.q!=goal||(g.lock&&t.p!=opened.p))return false;mid=t;return true;
  },close)!=1)return false;
  return go(g,mid,lim,maxD,[&](const State&t){return t==opened;},open)==1;
 }
};
const int order[]={0,1,2,3};
}
