/* Minimal memory-only SQLite VFS: no host files, clocks, randomness or networking. */
#include "sqlite3.h"
#include <stdlib.h>
#include <string.h>
static int open_file(sqlite3_vfs *v,const char *p,sqlite3_file *f,int flags,int *out){return SQLITE_CANTOPEN;}
static int access_file(sqlite3_vfs *v,const char *p,int flags,int *out){*out=0;return SQLITE_OK;}
static int full_path(sqlite3_vfs *v,const char *p,int n,char *out){sqlite3_snprintf(n,out,"%s",p);return SQLITE_OK;}
static int randomness(sqlite3_vfs *v,int n,char *out){memset(out,0,n);return n;}
static int sleep_us(sqlite3_vfs *v,int n){return 0;}
static int current_time(sqlite3_vfs *v,double *out){*out=2440587.5;return SQLITE_OK;}
static sqlite3_vfs vfs={.iVersion=1,.szOsFile=sizeof(sqlite3_file),.mxPathname=256,.zName="memory-only",.xOpen=open_file,.xAccess=access_file,.xFullPathname=full_path,.xRandomness=randomness,.xSleep=sleep_us,.xCurrentTime=current_time};
int sqlite3_os_init(void){return sqlite3_vfs_register(&vfs,1);}
int sqlite3_os_end(void){return SQLITE_OK;}
