#define _GNU_SOURCE
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <unistd.h>
#include <sys/syscall.h>
#include <sys/ioctl.h>
#include <linux/perf_event.h>
static int op(uint32_t type, uint64_t cfg){
  struct perf_event_attr a; memset(&a,0,sizeof a); a.size=sizeof a; a.type=type; a.config=cfg;
  a.disabled=1; a.exclude_kernel=1; a.exclude_hv=1;
  return syscall(SYS_perf_event_open,&a,0,-1,-1,0);
}
int main(){
  struct {const char*n;uint32_t t;uint64_t c;} ev[]={
   {"cache-misses(HW 3)",0,3},{"cache-refs(HW 2)",0,2},
   {"L1D read miss",3,0x10000},{"LL read miss",3,0x10002},{"LL read access",3,2}};
  int N=5; int fd[5];
  for(int i=0;i<N;i++){fd[i]=op(ev[i].t,ev[i].c);}
  size_t sizes[]={16<<10,256<<10,4<<20,256<<20};
  for(int s=0;s<4;s++){
    size_t sz=sizes[s], n=sz/8; uint64_t*p=aligned_alloc(64,sz);
    // random cyclic permutation over cache lines
    size_t L=sz/64; size_t*perm=malloc(L*sizeof(size_t));
    for(size_t i=0;i<L;i++)perm[i]=i;
    srand(1); for(size_t i=L-1;i>0;i--){size_t j=((size_t)rand()*65537+rand())%(i+1);size_t t=perm[i];perm[i]=perm[j];perm[j]=t;}
    for(size_t i=0;i<L;i++)p[perm[i]*8]=perm[(i+1)%L]*8;
    size_t k=perm[0]*8; for(size_t i=0;i<L;i++)k=p[k]; // warm
    size_t iters=20000000;
    for(int i=0;i<N;i++) if(fd[i]>=0){ioctl(fd[i],PERF_EVENT_IOC_RESET,0);ioctl(fd[i],PERF_EVENT_IOC_ENABLE,0);}
    for(size_t i=0;i<iters;i++)k=p[k];
    for(int i=0;i<N;i++) if(fd[i]>=0)ioctl(fd[i],PERF_EVENT_IOC_DISABLE,0);
    printf("working set %zu KiB, %zu dependent loads (sink %zu)\n",sz>>10,iters,k);
    for(int i=0;i<N;i++){uint64_t v=0; if(fd[i]>=0){read(fd[i],&v,8);printf("  %-22s %12llu  per load %.4f\n",ev[i].n,(unsigned long long)v,(double)v/iters);} else printf("  %-22s unavailable\n",ev[i].n);}
    free(p);free(perm);
  }
}
