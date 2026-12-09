#include <X11/Xlib.h>
#include <stdio.h>
int main(void) {
    Display *d = XOpenDisplay(NULL);
    if (!d) return 1;
    Window windows[2];
    for (int i=0;i<2;i++) {
        windows[i]=XCreateSimpleWindow(d,DefaultRootWindow(d),20+i*250,20,200,140,0,0,i?0xff0000:0x00ff00);
        XStoreName(d,windows[i],i?"Fixture-B":"Fixture-A");
        XSelectInput(d,windows[i],KeyPressMask);
        XMapWindow(d,windows[i]);
    }
    XSync(d,False);
    puts("ready"); fflush(stdout);
    while (1) {
        XEvent e; XNextEvent(d,&e);
        if(e.type==KeyPress) {puts(e.xkey.window==windows[0]?"A":"B"); fflush(stdout);}
    }
}
