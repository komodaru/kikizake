// An application that takes its events itself (nextEventMatchingMask:untilDate:inMode:dequeue: and
// sendEvent:) instead of calling run, as two programs of a Cocoa sample do. Declares what it uses;
// needs no SDK header.
typedef struct {
    double x, y;
} NSPoint;
typedef struct {
    double x, y, width, height;
} NSRect;
typedef long NSInteger;
typedef unsigned long NSUInteger;
typedef signed char BOOL;
@class NSString;
__attribute__((objc_root_class))
@interface NSObject {
    Class isa;
}
+ (instancetype)alloc;
- (instancetype)init;
@end
@interface NSString : NSObject
- (const char *)UTF8String;
@end
@interface NSDate : NSObject
+ (NSDate *)distantPast;
+ (NSDate *)distantFuture;
+ (NSDate *)dateWithTimeIntervalSinceNow:(double)seconds;
- (double)timeIntervalSinceNow;
@end
@interface NSView : NSObject
- (instancetype)initWithFrame:(NSRect)frame;
- (void)addSubview:(NSView *)view;
@end
@interface NSButton : NSView
+ (instancetype)buttonWithTitle:(NSString *)title target:(id)target action:(SEL)action;
- (void)setFrame:(NSRect)frame;
@end
@interface NSEvent : NSObject
+ (NSEvent *)mouseEventWithType:(NSUInteger)type location:(NSPoint)location modifierFlags:(NSUInteger)flags timestamp:(double)time windowNumber:(NSInteger)number context:(id)context eventNumber:(NSInteger)event clickCount:(NSInteger)clicks pressure:(float)pressure;
+ (NSEvent *)otherEventWithType:(NSUInteger)type location:(NSPoint)location modifierFlags:(NSUInteger)flags timestamp:(double)time windowNumber:(NSInteger)number context:(id)context subtype:(short)subtype data1:(NSInteger)first data2:(NSInteger)second;
- (NSUInteger)type;
- (NSPoint)locationInWindow;
- (NSUInteger)modifierFlags;
- (NSInteger)windowNumber;
@end
@interface NSWindow : NSObject
- (instancetype)initWithContentRect:(NSRect)rect styleMask:(NSUInteger)style backing:(NSUInteger)backing defer:(BOOL)defer;
- (NSView *)contentView;
- (NSInteger)windowNumber;
- (void)setIsVisible:(BOOL)flag;
- (void)makeKeyAndOrderFront:(id)sender;
- (void)setTitle:(NSString *)title;
@end
@interface NSTimer : NSObject
+ (NSTimer *)scheduledTimerWithTimeInterval:(double)interval target:(id)target selector:(SEL)selector userInfo:(id)info repeats:(BOOL)repeats;
@end
extern NSString *const NSDefaultRunLoopMode;
@interface NSApplication : NSObject
+ (NSApplication *)sharedApplication;
- (BOOL)setActivationPolicy:(NSInteger)policy;
- (void)activateIgnoringOtherApps:(BOOL)flag;
- (void)setDelegate:(id)delegate;
- (void)finishLaunching;
- (BOOL)isRunning;
- (NSEvent *)nextEventMatchingMask:(unsigned long long)mask untilDate:(NSDate *)date inMode:(NSString *)mode dequeue:(BOOL)dequeue;
- (void)sendEvent:(NSEvent *)event;
- (void)postEvent:(NSEvent *)event atStart:(BOOL)start;
- (NSEvent *)currentEvent;
- (void)updateWindows;
- (void)stop:(id)sender;
- (void)terminate:(id)sender;
@end
extern NSApplication *NSApp;
typedef struct {
    unsigned numer, denom;
} mach_timebase_info_data_t;
int mach_timebase_info(mach_timebase_info_data_t *);
unsigned long long mach_absolute_time(void);

int printf(const char *, ...);
int fflush(void *);
#define say(...) (printf(__VA_ARGS__), fflush(0))
#define ANY (~0ULL)

static int fired;
static int pressed;

@interface App : NSObject
@end
@implementation App
- (void)applicationWillFinishLaunching:(id)note { say("willFinishLaunching\n"); }
- (void)applicationDidFinishLaunching:(id)note { say("didFinishLaunching\n"); }
- (void)applicationWillTerminate:(id)note { say("willTerminate\n"); }
- (void)tick:(id)timer { fired++; }
- (void)press:(id)sender {
    NSEvent *now = [NSApp currentEvent];
    say("action %d current %d\n", ++pressed, now ? (int)[now type] : -1);
}
- (void)quit:(id)sender {
    say("quit\n");
    [NSApp terminate:sender];
    say("after terminate\n");
}
@end

static NSEvent *next(NSDate *until, unsigned long long mask, BOOL take) {
    return [NSApp nextEventMatchingMask:mask untilDate:until inMode:NSDefaultRunLoopMode dequeue:take];
}

static void show(const char *name, NSEvent *event) {
    if (!event) {
        say("%s nil\n", name);
        return;
    }
    NSPoint at = [event locationInWindow];
    say("%s type %d at %g %g flags %lu\n", name, (int)[event type], at.x, at.y, (unsigned long)[event modifierFlags]);
}

static void drain(const char *name, double seconds) {
    NSDate *until = [NSDate dateWithTimeIntervalSinceNow:seconds];
    for (int count = 0; count < 40; count++) {
        NSEvent *event = next(until, ANY, 1);
        if (!event)
            break;
        show(name, event);
        [NSApp sendEvent:event];
        [NSApp updateWindows];
    }
    say("%s drained\n", name);
}

int main(void) {
    [NSApplication sharedApplication];
    NSWindow *window = [[NSWindow alloc] initWithContentRect:(NSRect){100, 100, 300, 300} styleMask:15 backing:2 defer:0];
    [window setIsVisible:1];
    App *app = [[App alloc] init];
    [NSApp setDelegate:app];
    [NSApp finishLaunching];
    say("launched running %d\n", [NSApp isRunning]);
    show("current", [NSApp currentEvent]);

    drain("past", -1);
    drain("wait", 0.5);

    mach_timebase_info_data_t base = {0, 0};
    mach_timebase_info(&base);
    say("timebase %u/%u\n", base.numer, base.denom);
    unsigned long long start = mach_absolute_time();
    show("empty", next([NSDate distantPast], ANY, 1));
    say("past returns within 50ms %d\n", (mach_absolute_time() - start) * base.numer / base.denom < 50000000ULL);
    start = mach_absolute_time();
    show("timeout", next([NSDate dateWithTimeIntervalSinceNow:0.2], ANY, 1));
    say("timeout waited 200ms %d\n", (mach_absolute_time() - start) * base.numer / base.denom >= 199000000ULL);

    [NSTimer scheduledTimerWithTimeInterval:0.05 target:app selector:@selector(tick:) userInfo:0 repeats:1];
    show("past-with-timer", next([NSDate distantPast], ANY, 1));
    say("fired %d\n", fired > 0);
    show("timer-wait", next([NSDate dateWithTimeIntervalSinceNow:0.3], ANY, 1));
    say("fired while waiting %d\n", fired >= 3);

    NSEvent *own = [NSEvent otherEventWithType:15 location:(NSPoint){7, 8} modifierFlags:0x20000 timestamp:0 windowNumber:0 context:0 subtype:1 data1:2 data2:3];
    [NSApp postEvent:own atStart:0];
    show("key-only", next([NSDate distantPast], 1ULL << 10, 1));
    NSEvent *peeked = next([NSDate distantPast], ANY, 0);
    show("peek", peeked);
    NSEvent *again = next([NSDate distantFuture], ANY, 0);
    say("peek twice same %d posted %d\n", peeked == again, peeked == own);
    NSEvent *taken = next([NSDate distantFuture], 1ULL << 15, 1);
    show("take", taken);
    say("current is taken %d\n", [NSApp currentEvent] == taken);
    show("after-take", next([NSDate distantPast], ANY, 1));

    [NSApp setActivationPolicy:0];
    NSButton *button = [NSButton buttonWithTitle:@"Press" target:app action:@selector(press:)];
    [button setFrame:(NSRect){100, 100, 100, 32}];
    [[window contentView] addSubview:button];
    [window makeKeyAndOrderFront:0];
    [NSApp activateIgnoringOtherApps:1];
    drain("activate", 0.5);

    NSPoint middle = {150, 116};
    NSInteger number = [window windowNumber];
    [NSApp postEvent:[NSEvent mouseEventWithType:1 location:middle modifierFlags:0 timestamp:0 windowNumber:number context:0 eventNumber:1 clickCount:1 pressure:1] atStart:0];
    [NSApp postEvent:[NSEvent mouseEventWithType:2 location:middle modifierFlags:0 timestamp:0 windowNumber:number context:0 eventNumber:2 clickCount:1 pressure:0] atStart:0];
    drain("click", 0.5);
    say("pressed %d\n", pressed);

    NSButton *quit = [NSButton buttonWithTitle:@"Quit" target:app action:@selector(quit:)];
    [quit setFrame:(NSRect){100, 40, 100, 32}];
    [[window contentView] addSubview:quit];
    NSPoint low = {150, 56};
    [NSApp postEvent:[NSEvent mouseEventWithType:1 location:low modifierFlags:0 timestamp:0 windowNumber:number context:0 eventNumber:3 clickCount:1 pressure:1] atStart:0];
    [NSApp postEvent:[NSEvent mouseEventWithType:2 location:low modifierFlags:0 timestamp:0 windowNumber:number context:0 eventNumber:4 clickCount:1 pressure:0] atStart:0];
    drain("quit-click", 0.5);
    say("end of main\n");
    return 3;
}
