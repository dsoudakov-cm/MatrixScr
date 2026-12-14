#define _POSIX_C_SOURCE 200809L
#include "../rain.h"
#include <X11/Xlib.h>
#include <X11/Xutil.h>
#include <X11/Xatom.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <math.h>

static const char help[] =
    "matrix-rain [--fullscreen | -root | -window-id XID] [--red | --blue]\n"
    "  --density 0..4  --size 0..4  --palette 0..5  --speed 0..5\n"
    "  --length 0..4   --camera 0..5  --effect 0..4\n"
    "Standalone controls: 1/2/3 classic/red/blue, Space camera, C color, E effect, Esc quit.\n";
static const char *keys[]={"--density","--size","--palette","--speed","--length","--camera","--effect"};
static const int counts[]={5,5,6,6,5,6,5};
static uint32_t set_field(uint32_t o,int i,int n){
    return (o & ~(15u << (i*4))) | ((unsigned)n << (i*4));
}
static Window xid(const char *s){
    char *end;
    Window id=strtoul(s,&end,0);
    if(!id||*end){fprintf(stderr,"Invalid X11 window ID\n");exit(2);}
    return id;
}
static double now(void){
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC,&t);
    return t.tv_sec+t.tv_nsec*1e-9;
}
int main(int argc,char **argv){
    uint32_t opts=rain_preset(0);
    int root=0,full=0;
    const char *env=getenv("XSCREENSAVER_WINDOW");
    Window target=env && *env ? xid(env) : 0;
    for(int i=1;i<argc;i++){
        const char *arg=argv[i];
        if(!strcmp(arg,"--help")){fputs(help,stdout);return 0;}
        if(!strcmp(arg,"--fullscreen"))full=1;
        else if(!strcmp(arg,"-root")||!strcmp(arg,"--root"))root=1;
        else if((!strcmp(arg,"-window-id")||!strcmp(arg,"--window-id")) && i+1<argc)target=xid(argv[++i]);
        else if(!strcmp(arg,"--red"))opts=rain_preset(1);
        else if(!strcmp(arg,"--blue"))opts=rain_preset(2);
        else {
            int k=0;
            while(k<7 && strcmp(arg,keys[k]))k++;
            if(k==7||i+1==argc){fputs(help,stderr);return 2;}
            const char *v=argv[++i];
            if(v[0]<'0'||v[0]>='0'+counts[k]||v[1]){fputs(help,stderr);return 2;}
            opts=set_field(opts,k,v[0]-'0');
        }
    }
    Display *d=XOpenDisplay(NULL);
    if(!d){fprintf(stderr,"An X11 display is required.\n");return 1;}
    int screen=DefaultScreen(d);
    Window desktop=RootWindow(d,screen);
    if(root&&!target)target=desktop;
    int embedded=target!=0;
    Atom quit=XInternAtom(d,"WM_DELETE_WINDOW",False);
    if(!embedded){
        target=XCreateSimpleWindow(d,desktop,0,0,full?DisplayWidth(d,screen):960,
                                  full?DisplayHeight(d,screen):540,0,0,0);
        XStoreName(d,target,"Matrix Rain");
        XSetWMProtocols(d,target,&quit,1);
        if(full){
            Atom state=XInternAtom(d,"_NET_WM_STATE",False);
            Atom mode=XInternAtom(d,"_NET_WM_STATE_FULLSCREEN",False);
            XChangeProperty(d,target,state,XA_ATOM,32,PropModeReplace,(unsigned char*)&mode,1);
        }
        XMapRaised(d,target);
    }
    XSelectInput(d,target,StructureNotifyMask|(embedded?0:KeyPressMask|ButtonPressMask));
    XWindowAttributes a;
    if(!XGetWindowAttributes(d,target,&a)||a.visual->red_mask!=0xff0000 ||
       a.visual->green_mask!=0xff00||a.visual->blue_mask!=0xff){
        fprintf(stderr,"A TrueColor RGB display is required.\n");return 1;
    }
    GC gc=XCreateGC(d,target,0,NULL);
    void *scene=rain_new();
    XImage *image=NULL;
    int w=a.width,h=a.height,done=0,status=0;
    while(!done){
        double start=now();
        while(XPending(d)){
            XEvent e;XNextEvent(d,&e);
            if(e.type==DestroyNotify||(!embedded&&e.type==ClientMessage&&(Atom)e.xclient.data.l[0]==quit))done=1;
            if(e.type==ConfigureNotify){w=e.xconfigure.width;h=e.xconfigure.height;}
            if(!embedded&&e.type==ButtonPress&&full)done=1;
            if(!embedded&&e.type==KeyPress){
                KeySym k=XLookupKeysym(&e.xkey,0);
                if(k==XK_Escape||k==XK_q)done=1;
                else if(k>=XK_1&&k<=XK_3)opts=rain_preset(k-XK_1);
                else if(k==XK_space||k==XK_c||k==XK_e){
                    int i=k==XK_c?2:k==XK_e?6:5;
                    opts=set_field(opts,i,(((opts>>(i*4))&15)+1)%counts[i]);
                }
            }
        }
        if(done)break;
        if(!image||image->width!=w||image->height!=h){
            if(image)XDestroyImage(image);
            image=XCreateImage(d,a.visual,a.depth,ZPixmap,0,NULL,w,h,32,0);
            if(!image||image->bits_per_pixel!=32||w>16384||h>16384||
               !(image->data=calloc(h,image->bytes_per_line))){status=1;break;}
        }
        rain_frame(scene,(uint32_t*)image->data,w,h,opts);
        XPutImage(d,target,gc,image,0,0,0,0,w,h);
        XFlush(d);
        double delay=1./30-(now()-start);
        if(delay>0){struct timespec wait={0,(long)(delay*1e9)};nanosleep(&wait,NULL);}
    }
    if(image)XDestroyImage(image);
    rain_free(scene);
    XFreeGC(d,gc);
    XCloseDisplay(d);
    return status;
}
