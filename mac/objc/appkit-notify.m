// The notifications the WindowAndMessages example of a Cocoa sample registers for: how the default
// center delivers to observers, and which window notifications arrive while the window is shown and
// the application runs. Declares what it uses; needs no SDK header.
typedef struct {
    double x, y, width, height;
} NSRect;
typedef long NSInteger;
typedef unsigned long NSUInteger;
typedef signed char BOOL;
@class NSString, NSView;
__attribute__((objc_root_class))
@interface NSObject {
    Class isa;
}
+ (instancetype)alloc;
- (instancetype)init;
- (NSUInteger)retainCount;
- (void)release;
@end
@interface NSString : NSObject
- (const char *)UTF8String;
@end
@interface NSNotification : NSObject
- (NSString *)name;
- (id)object;
- (id)userInfo;
@end
@interface NSNotificationCenter : NSObject
+ (NSNotificationCenter *)defaultCenter;
- (void)addObserver:(id)observer selector:(SEL)selector name:(NSString *)name object:(id)object;
- (void)postNotificationName:(NSString *)name object:(id)object;
- (void)removeObserver:(id)observer;
@end
@interface NSWindow : NSObject
- (instancetype)initWithContentRect:(NSRect)rect styleMask:(NSUInteger)style backing:(NSUInteger)backing defer:(BOOL)defer;
- (void)setTitle:(NSString *)title;
- (void)setIsVisible:(BOOL)flag;
- (void)makeMainWindow;
- (void)performClose:(id)sender;
- (void)close;
@end
@interface NSTimer : NSObject
+ (NSTimer *)scheduledTimerWithTimeInterval:(double)interval target:(id)target selector:(SEL)selector userInfo:(id)info repeats:(BOOL)repeats;
@end
@interface NSApplication : NSObject
+ (NSApplication *)sharedApplication;
- (BOOL)setActivationPolicy:(NSInteger)policy;
- (void)run;
- (void)terminate:(id)sender;
@end
extern NSString *const NSWindowDidEnterFullScreenNotification;
extern NSString *const NSWindowDidExitFullScreenNotification;
extern NSString *const NSWindowDidMoveNotification;
extern NSString *const NSWindowDidResizeNotification;
extern NSString *const NSWindowDidMiniaturizeNotification;
extern NSString *const NSWindowDidDeminiaturizeNotification;
extern NSString *const NSWindowWillCloseNotification;

int printf(const char *, ...);
int fflush(void *);
#define say(...) (printf(__VA_ARGS__), fflush(0))

static NSWindow *window;
static int step;

@interface Observer : NSObject {
  @public
    const char *tag;
}
@end
@implementation Observer
- (void)heard:(NSNotification *)note {
    say("%s heard %s: window %d other %d info %d\n", tag, [[note name] UTF8String], [note object] == window,
        [note object] != window && [note object] != 0, [note userInfo] != 0);
}
@end

@interface Window : NSWindow
@end
@implementation Window
- (void)windowDidMove:(NSNotification *)note {
    say("window: moved, object is window %d\n", [note object] == window);
}
- (void)windowDidResize:(NSNotification *)note {
    say("window: resized, object is window %d\n", [note object] == window);
}
- (BOOL)windowShouldClose:(id)sender {
    say("should close\n");
    return 1;
}
@end

static Observer *observer(const char *tag) {
    Observer *made = [[Observer alloc] init];
    made->tag = tag;
    return made;
}

@interface App : NSObject
@end
@implementation App
- (void)step:(id)timer {
    step++;
    say("step %d\n", step);
    if (step == 1) {
        [window performClose:0];
        say("performClose: returned\n");
    } else {
        [[NSApplication sharedApplication] terminate:0];
    }
}
@end

int main(void) {
    NSNotificationCenter *center = [NSNotificationCenter defaultCenter];
    Observer *first = observer("first");
    Observer *second = observer("second");
    NSString *name = NSWindowDidMoveNotification;
    say("same center %d\n", center == [NSNotificationCenter defaultCenter]);
    say("names: %s %s\n", [NSWindowDidDeminiaturizeNotification UTF8String], [NSWindowWillCloseNotification UTF8String]);
    NSUInteger before = [first retainCount];
    [center addObserver:second selector:@selector(heard:) name:name object:0];
    [center addObserver:first selector:@selector(heard:) name:name object:0];
    [center addObserver:second selector:@selector(heard:) name:name object:0];
    say("observer held %lu then %lu\n", before, [first retainCount]);
    [center addObserver:first selector:@selector(heard:) name:NSWindowDidResizeNotification object:center];
    say("post to all\n");
    [center postNotificationName:name object:0];
    say("post with an object\n");
    [center postNotificationName:name object:first];
    say("post filtered, wrong object\n");
    [center postNotificationName:NSWindowDidResizeNotification object:first];
    say("post filtered, right object\n");
    [center postNotificationName:NSWindowDidResizeNotification object:center];
    [center removeObserver:second];
    say("post after removing second\n");
    [center postNotificationName:name object:0];
    [center removeObserver:first];
    say("post after removing both\n");
    [center postNotificationName:name object:0];

    NSApplication *app = [NSApplication sharedApplication];
    [app setActivationPolicy:0];
    window = [[Window alloc] initWithContentRect:(NSRect){100, 600, 300, 300} styleMask:15 backing:2 defer:0];
    say("made\n");
    [window setTitle:@"Window and Messages"];
    [window setIsVisible:1];
    say("visible\n");
    Observer *watch = observer("watch");
    [center addObserver:window selector:@selector(windowDidMove:) name:NSWindowDidMoveNotification object:window];
    [center addObserver:window selector:@selector(windowDidResize:) name:NSWindowDidResizeNotification object:window];
    [center addObserver:watch selector:@selector(heard:) name:NSWindowDidEnterFullScreenNotification object:window];
    [center addObserver:watch selector:@selector(heard:) name:NSWindowDidExitFullScreenNotification object:window];
    [center addObserver:watch selector:@selector(heard:) name:NSWindowDidMiniaturizeNotification object:window];
    [center addObserver:watch selector:@selector(heard:) name:NSWindowDidDeminiaturizeNotification object:window];
    [center addObserver:watch selector:@selector(heard:) name:NSWindowWillCloseNotification object:window];
    [window makeMainWindow];
    say("running\n");
    [NSTimer scheduledTimerWithTimeInterval:1.0 target:[[App alloc] init] selector:@selector(step:) userInfo:0 repeats:1];
    [app run];
    say("run returned\n");
    return 0;
}
