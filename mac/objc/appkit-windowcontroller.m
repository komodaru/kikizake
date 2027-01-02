// What NSWindowController does with a window that the program made, and when it calls its own loading
// methods. Declares what it uses; needs no SDK header.
typedef struct {
    double x, y, width, height;
} NSRect;
typedef long NSInteger;
typedef unsigned long NSUInteger;
typedef signed char BOOL;
@class NSWindow;
__attribute__((objc_root_class))
@interface NSObject {
    Class isa;
}
+ (instancetype)alloc;
- (instancetype)init;
@end
@interface NSWindowController : NSObject
- (instancetype)initWithWindow:(NSWindow *)window;
- (NSWindow *)window;
- (void)setWindow:(NSWindow *)window;
- (BOOL)isWindowLoaded;
- (id)document;
- (void)showWindow:(id)sender;
- (void)close;
- (void)windowDidLoad;
- (void)windowWillLoad;
- (void)loadWindow;
@end
@interface NSWindow : NSObject
- (instancetype)initWithContentRect:(NSRect)rect styleMask:(NSUInteger)style backing:(NSUInteger)backing defer:(BOOL)defer;
- (BOOL)isVisible;
- (id)windowController;
- (void)setReleasedWhenClosed:(BOOL)flag;
@end
@interface NSApplication : NSObject
+ (NSApplication *)sharedApplication;
- (BOOL)setActivationPolicy:(NSInteger)policy;
@end

int printf(const char *, ...);
int fflush(void *);
#define say(...) (printf(__VA_ARGS__), fflush(0))
void *objc_autoreleasePoolPush(void);
void objc_autoreleasePoolPop(void *pool);

@interface Controller : NSWindowController
@end
@implementation Controller
- (void)windowWillLoad { say("windowWillLoad\n"); }
- (void)windowDidLoad { say("windowDidLoad\n"); }
- (void)loadWindow { say("loadWindow\n"); }
@end

static NSWindow *window_(void) {
    NSWindow *window = [[NSWindow alloc] initWithContentRect:(NSRect){0, 0, 200, 100} styleMask:3 backing:2 defer:0];
    [window setReleasedWhenClosed:0];
    return window;
}

int main(void) {
    void *pool = objc_autoreleasePoolPush();
    [[NSApplication sharedApplication] setActivationPolicy:0];
    NSWindow *window = window_();
    Controller *controller = [[Controller alloc] initWithWindow:window];
    say("made loaded %d window %d document %d\n", [controller isWindowLoaded], [controller window] == window, [controller document] == 0);
    say("back %d\n", [window windowController] == controller);
    say("visible %d\n", [window isVisible]);
    [controller showWindow:0];
    say("shown %d\n", [window isVisible]);
    [controller close];
    say("closed %d window %d\n", [window isVisible], [controller window] == window);
    NSWindow *other = window_();
    [controller setWindow:other];
    say("set %d %d old %d\n", [controller window] == other, [other windowController] == controller, [window windowController] == 0);
    [controller setWindow:0];
    say("none %d loaded %d old %d\n", [controller window] == 0, [controller isWindowLoaded], [other windowController] == 0);

    Controller *empty = [[Controller alloc] initWithWindow:0];
    say("empty loaded %d\n", [empty isWindowLoaded]);
    say("window %d\n", [empty window] == 0);
    say("empty loaded %d\n", [empty isWindowLoaded]);
    NSWindowController *plain = [[NSWindowController alloc] init];
    say("plain loaded %d window %d\n", [plain isWindowLoaded], [plain window] == 0);
    objc_autoreleasePoolPop(pool);
    return 0;
}
