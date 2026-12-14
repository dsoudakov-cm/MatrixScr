// Emulate XScreenSaver handing its own XID to the child, then resizing it.
#define _POSIX_C_SOURCE 200809L
#include <X11/Xlib.h>
#include <X11/Xutil.h>
#include <stdlib.h>
#include <unistd.h>
#include <stdio.h>
#include <signal.h>
#include <sys/wait.h>
#include <time.h>

int main(void){
    Display *d=XOpenDisplay(NULL);
    if(!d)return 1;
    Window w=XCreateSimpleWindow(d,DefaultRootWindow(d),0,0,640,360,0,0,0);
    XMapWindow(d,w);
    XSync(d,False);
    char id[64];
    snprintf(id,sizeof id,"0x%lx",w);
    setenv("XSCREENSAVER_WINDOW",id,1);
    pid_t pid=fork();
    if(pid<0)return 2;
    if(!pid){execl("dist/matrix-rain","matrix-rain","-root","--blue",NULL);_exit(1);}
    int seen=0;
    for(int step=0;step<2;step++){
        if(step)XResizeWindow(d,w,400,240);
        XSync(d,False);
        for(int trial=0;trial<50;trial++){
            nanosleep(&(struct timespec){0,50000000},NULL);
            XImage *img=XGetImage(d,w,0,0,400,240,AllPlanes,ZPixmap);
            int lit=0;
            for(int y=0;y<240;y++)for(int x=0;x<400;x++)if(XGetPixel(img,x,y)&255)lit++;
            XDestroyImage(img);
            if(lit>100){seen++;break;}
        }
    }
    XDestroyWindow(d,w);
    XSync(d,False);
    int status;
    for(int i=0;i<50;i++){
        if(waitpid(pid,&status,WNOHANG)==pid)
            return seen==2 && WIFEXITED(status)&&WEXITSTATUS(status)==0?0:1;
        nanosleep(&(struct timespec){0,50000000},NULL);
    }
    kill(pid,SIGTERM);
    return 1;
}
