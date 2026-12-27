// Independent bit-mask implementation. Cross-check the first three relaxations
// with packing.py, and add a fourth requiring a possible body at every link
// of a push. A motor may never displace itself. Destructible rails can supply
// spacers without being required at the end. A pass is never sufficient.
#include <bits/stdc++.h>
using namespace std;
using U=uint64_t;
U b(int i){return U(1)<<i;}
int one(U a){return __builtin_ctzll(a);}
#define each(i,UVAR) for(U aa##i=(UVAR),i;aa##i&&(i=one(aa##i),1);aa##i&=aa##i-1)
bool has(string_view g,char c){return g.find(c)!=string_view::npos;}
struct View{
 int X,Y,w,h,n,closed,slot;
 string a;
 U hole=0,full=0,bases=0,door=0;
 int inc[64]{};
 View(string tag){
   int style,x,y,z,f,p;
   istringstream in(tag);in>>X>>Y>>closed>>style>>x>>y>>z>>f>>p>>a;
   w=a.find('/');erase(a,'/');n=a.size();h=n/w;assert(n<64&&w*h==n);
   full=b(n)-1;
   slot=(z==0&&x>=X&&x<X+w&&y<=Y&&y>Y-h)?(Y-y)*w+x-X:-1;
   for(int i=0;i<n;i++){
      int u=X+i%w,v=Y-i/w;
      if(u>=0&&u<=2&&v>=0&&v<=2)hole|=b(i);
      char c=a[i];
      if(has("rRj",c))inc[i]=1;
      if(has("lWh",c))inc[i]=-1;
      if(has("dDe",c))inc[i]=w;
      if(has("uUg",c))inc[i]=-w;
      if(inc[i])bases|=b(i);
      if(has("#Q",c))door|=b(i);
   }
   assert(__builtin_popcountll(hole)==9);
 }
 bool test(int mode,int target=-1){
   const bool opening=target==-1?closed:target;
   U rock=0,keep=door|bases,opt=0;
   if(mode>=2){
      for(int i=0;i<n;i++){
        if(has("FHJIk",a[i])||slot==i)rock|=b(i);
        if(has("<>^vNBcCGLT_*$@P:i%zf",a[i]))keep|=b(i);
        if(has("q~",a[i]))opt|=b(i);
      }
   }
   U cells[64]{},diff[64]{};
   each(j,keep|opt)cells[j]=b(j);
   U anchored=keep;
   // cells[j] is the set of labels possibly occupying j. Anchored labels
   // (and rocks) cannot yet be absent. Propagate every action in parallel.
   for(;;){
      fill(diff,diff+n,0);
      for(int p=0;p<n;p++)if(cells[p]&bases){
        each(m,cells[p]&bases){
          int ray[13],d=inc[m],len=0,last=-1;
          for(int j=p+d;len<13&&j>=0&&j<n&&abs(j%w-(j-d)%w)<=1&&!(rock&b(j));j+=d){
             if(mode<2||!(anchored&b(j)))last=len;
             ray[len++]=j;
          }
          if(len<2)continue;
          if((mode==0||!has("RWDU",a[m]))&&(mode<2||!(anchored&b(ray[0]))))diff[ray[0]]|=cells[ray[1]]&~b(m);
          if(mode>=3){
             int k=0;
             while(k<last&&(cells[ray[k]]&~b(m)))k++;
             if(k<last&&!(cells[ray[k]]&~b(m)))last=k;
             while(last>0&&(anchored&b(ray[last])))last--;
          }
          for(int k=0;k<last;k++)diff[ray[k+1]]|=cells[ray[k]]&~b(m);
        }
      }
      U change=0;
      for(int j=0;j<n;j++){change|=diff[j]&~cells[j];cells[j]|=diff[j];}
      if(!change)break;
      anchored&=~change;
   }
   // Matching in the opposite direction to the Python implementation.
   // Closed: each of the nine cells is mandatory. Fill every vacant region
   // with dummies except the closed aperture. Open: only real bodies need
   // a slot, every cell in the aperture is excluded.
   U dest[64]{};
   for(int j=0;j<n;j++)if(!opening||!(hole&b(j))){
      U src=cells[j]&keep;
      if(hole&b(j))src&=door;
      each(k,src)dest[k]|=b(j);
   }
   int owner[64];fill(owner,owner+n,-1);
   U seen=0;
   auto assign=[&](auto&&self,int i)->bool{
     U candidates=dest[i]&~seen;
     while(candidates){
       int k=one(candidates);seen|=b(k);
       if(owner[k]<0||self(self,owner[k])){owner[k]=i;return true;}
       candidates&=~seen;
     }return false;
   };
   each(i,keep){seen=0;if(!assign(assign,i))return false;}
   if(!opening)each(i,full&~(keep|rock)){
      dest[i]=full&~(hole|rock);
      seen=0;if(!assign(assign,i))return false;
   }
   return true;
 }
};
int main(int argc,char**argv){
 ios::sync_with_stdio(false);cin.tie(nullptr);
 string t;while(getline(cin,t)){
    View p(t);
    if(argc>=2){cout<<p.test(atoi(argv[1]))<<'\n';continue;}
    for(int m=0;m<4;m++)cout<<p.test(m);
    cout<<'\n';
 }
}
