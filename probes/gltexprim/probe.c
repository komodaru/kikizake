/* Textured points, lines and smooth triangles on the GDI generic renderer: which mipmap level and texel a pixel gets,
 * depending on what was drawn before it. Each case uses a fresh context. */
#include <windows.h>
#include <GL/gl.h>
#include <stdio.h>

#define W 40
#define H 16
static unsigned char *bits;
static HDC dc;

static void texture(void) {
    static unsigned char image[8 * 8 * 4];
    int level, size, i, j;
    for (level = 0, size = 8; size; level++, size /= 2) {
        for (j = 0; j < size; j++) {
            for (i = 0; i < size; i++) {
                unsigned char *p = image + 4 * (j * size + i);
                p[0] = level == 0 ? (unsigned char)(32 * i + 16) : 0;
                p[1] = level == 0 ? (unsigned char)(32 * j + 16) : 0;
                p[2] = (unsigned char)(level == 0 ? 0 : level == 1 ? 100 : level == 2 ? 180 : 255);
                p[3] = 255;
            }
        }
        glTexImage2D(GL_TEXTURE_2D, level, 4, size, size, 0, GL_RGBA, GL_UNSIGNED_BYTE, image);
    }
}

static void filters(GLint min) {
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, min);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_NEAREST);
}

/* A filled triangle away from the probed rows; s grows by `ds` per pixel in x, t by `dt` per pixel in y. */
static void leave(float ds, float dt) {
    glBegin(GL_TRIANGLES);
    glTexCoord2f(0, 0);
    glVertex2f(24, 1);
    glTexCoord2f(ds * 14, 0);
    glVertex2f(38, 1);
    glTexCoord2f(0, dt * 14);
    glVertex2f(24, 15);
    glEnd();
}

static void line(float y, float s0, float s1) {
    glBegin(GL_LINES);
    glTexCoord2f(s0, 0.3f);
    glVertex2f(1, y);
    glTexCoord2f(s1, 0.3f);
    glVertex2f(17, y);
    glEnd();
}

static void smooth_triangle(float ds, float dt) {
    glEnable(GL_POLYGON_SMOOTH);
    glBegin(GL_TRIANGLES);
    glTexCoord2f(0.01f, 0.01f);
    glVertex2f(1, 2);
    glTexCoord2f(0.01f + ds * 16, 0.01f);
    glVertex2f(17, 2);
    glTexCoord2f(0.01f, 0.01f + dt * 12);
    glVertex2f(1, 14);
    glEnd();
    glDisable(GL_POLYGON_SMOOTH);
}

static void show(const char *name, int x0, int x1, int y, const char *expect) {
    int x;
    glFinish();
    printf("%s (expect %s):", name, expect);
    for (x = x0; x < x1; x++) {
        const unsigned char *p = bits + 4 * ((H - 1 - y) * W + x);
        printf(" %02x%02x%02x", p[2], p[1], p[0]);
    }
    printf("\n");
}

static HGLRC begin(void) {
    HGLRC context = wglCreateContext(dc);
    wglMakeCurrent(dc, context);
    glViewport(0, 0, W, H);
    glMatrixMode(GL_PROJECTION);
    glLoadIdentity();
    glOrtho(0, W, 0, H, -1, 1);
    glMatrixMode(GL_MODELVIEW);
    glClearColor(0, 0, 0, 0);
    glClear(GL_COLOR_BUFFER_BIT);
    glEnable(GL_TEXTURE_2D);
    glTexEnvi(GL_TEXTURE_ENV, GL_TEXTURE_ENV_MODE, GL_REPLACE);
    texture();
    filters(GL_NEAREST_MIPMAP_NEAREST);
    return context;
}

static void end(HGLRC context) {
    wglMakeCurrent(NULL, NULL);
    wglDeleteContext(context);
}

int main(void) {
    BITMAPINFO info = {0};
    PIXELFORMATDESCRIPTOR format = {0};
    HBITMAP bitmap;
    HGLRC c;
    info.bmiHeader.biSize = sizeof info.bmiHeader;
    info.bmiHeader.biWidth = W;
    info.bmiHeader.biHeight = H;
    info.bmiHeader.biPlanes = 1;
    info.bmiHeader.biBitCount = 32;
    dc = CreateCompatibleDC(NULL);
    bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, (void **)&bits, NULL, 0);
    SelectObject(dc, bitmap);
    format.nSize = sizeof format;
    format.nVersion = 1;
    format.dwFlags = PFD_DRAW_TO_BITMAP | PFD_SUPPORT_OPENGL;
    format.cColorBits = 32;
    SetPixelFormat(dc, ChoosePixelFormat(dc, &format), &format);

    c = begin();
    printf("renderer %s %s\n", (const char *)glGetString(GL_RENDERER), (const char *)glGetString(GL_VERSION));
    /* rho = 8 texels * ds per pixel */
    line(2.5f, 0, 8);
    show("A fresh, line ds=1/2", 1, 17, 2, "level 2 = 0000b4");
    end(c);

    c = begin();
    line(2.5f, 0, 2);
    show("A2 fresh, line ds=1/8", 1, 17, 2, "level 0");
    leave(0, 1);
    line(5.5f, 0, 2);
    show("B after triangle dt=1", 1, 17, 5, "level 3 = 0000ff");
    glDisable(GL_TEXTURE_2D);
    leave(0, 0);
    glEnable(GL_TEXTURE_2D);
    line(8.5f, 0, 2);
    show("C after untextured triangle", 1, 17, 8, "level 3 = 0000ff");
    leave(0.01f, 0.01f);
    line(11.5f, 0, 2);
    show("C2 after small triangle", 1, 17, 11, "level 0");
    end(c);

    c = begin();
    leave(0, 1);
    glEnable(GL_LINE_SMOOTH);
    glHint(GL_LINE_SMOOTH_HINT, GL_NICEST);
    line(2.5f, 0, 2);
    show("B-smooth after triangle dt=1", 1, 17, 2, "level 3, blue ff");
    end(c);

    c = begin();
    filters(GL_NEAREST);
    leave(0, 1);
    filters(GL_NEAREST_MIPMAP_NEAREST);
    line(2.5f, 0, 2);
    show("H after GL_NEAREST triangle dt=1", 1, 17, 2, "level 3 = 0000ff");
    end(c);

    c = begin();
    smooth_triangle(0.5f, 0.5f);
    show("E fresh, smooth triangle ds=dt=1/2", 2, 10, 4, "level 0 (no level of its own)");
    end(c);

    c = begin();
    leave(0, 1);
    smooth_triangle(0.01f, 0.01f);
    show("D after triangle dt=1, smooth triangle magnified", 2, 10, 4, "level 3 = 0000ff");
    end(c);

    c = begin();
    line(15.5f, 0, 8);
    smooth_triangle(0.01f, 0.01f);
    show("D2 after line ds=1/2, smooth triangle magnified", 2, 10, 4, "level 2 = 0000b4");
    end(c);

    c = begin();
    leave(0, 1);
    glTexCoord4f(1.5f, 0.3f, 0, 2);
    glBegin(GL_POINTS);
    glVertex2f(2.5f, 2.5f);
    glEnd();
    show("F aliased point q=2 after triangle", 2, 3, 2, "level 0, red d0 (column 6)");
    glPointSize(3);
    glBegin(GL_POINTS);
    glVertex2f(8.5f, 2.5f);
    glEnd();
    show("F2 wide point q=2", 7, 10, 2, "red d0 (column 6)");
    glEnable(GL_POINT_SMOOTH);
    glBegin(GL_POINTS);
    glVertex2f(14.5f, 2.5f);
    glEnd();
    show("F3 smooth point q=2", 13, 16, 2, "column 4 = red 90 (scaled by nothing; alpha unused)");
    end(c);

    c = begin();
    glBegin(GL_LINES);
    glTexCoord4f(1.5f, 0.3f, 0, 2);
    glVertex2f(1, 2.5f);
    glTexCoord4f(3.5f, 0.3f, 0, 2);
    glVertex2f(17, 2.5f);
    glEnd();
    show("G line q=2, s 1.5..3.5", 1, 17, 2, "s/q = 0.75+2f, level 1 = 000064 since rho=8*4/16/2=1 -> level 0");
    end(c);
    return 0;
}
