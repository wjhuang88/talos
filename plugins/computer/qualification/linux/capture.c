// Xvfb-only fixture: every pixel belongs to a synthetic window or its test root.
#include <stdio.h>
#include <X11/Xlib.h>
#include <X11/Xutil.h>
#include <X11/extensions/Xcomposite.h>

static int solid_color(Display *display, Drawable drawable, int origin,
                       int width, int height, unsigned long color) {
    XImage *image = XGetImage(display, drawable, origin, origin, width, height,
                              AllPlanes, ZPixmap);
    if (!image) return 0;
    int matches = 0;
    for (int y = 0; y < height; y++) {
        for (int x = 0; x < width; x++) {
            matches += XGetPixel(image, x, y) == color;
        }
    }
    XDestroyImage(image);
    printf("%d/%d pixels matched %#lx\n", matches, width * height, color);
    return matches == width * height;
}

int main(void) {
    Display *display = XOpenDisplay(NULL);
    if (!display) return 1;
    Window root = DefaultRootWindow(display);
    Window target = XCreateSimpleWindow(display, root, 30, 30, 160, 120, 0, 0, 0x00ff00);
    Window cover = XCreateSimpleWindow(display, root, 30, 30, 160, 120, 0, 0, 0xff0000);
    XMapWindow(display, target);
    XMapRaised(display, cover);
    XCompositeRedirectWindow(display, target, CompositeRedirectAutomatic);
    Pixmap original = XCompositeNameWindowPixmap(display, target);
    int passed = solid_color(display, root, 30, 160, 120, 0xff0000)
              && solid_color(display, original, 0, 160, 120, 0x00ff00);

    XResizeWindow(display, target, 80, 60);
    XSetWindowBackground(display, target, 0x0000ff);
    XClearWindow(display, target);
    Pixmap resized = XCompositeNameWindowPixmap(display, target);
    XDestroyWindow(display, target);
    passed = passed && solid_color(display, original, 0, 160, 120, 0x00ff00)
                    && solid_color(display, resized, 0, 80, 60, 0x0000ff);
    XFreePixmap(display, original);
    XFreePixmap(display, resized);
    XCloseDisplay(display);
    return passed ? 0 : 1;
}
