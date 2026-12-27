// A sheet's completion handler that is a block holding an object, closing the window under the sheet
// and stopping the application, as the Window example of a Cocoa sample does. Declares what it uses;
// needs no SDK header.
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
- (instancetype)retain;
- (void)release;
@end
@interface NSString : NSObject
@end
@interface NSView : NSObject
- (instancetype)initWithFrame:(NSRect)frame;
- (void)addSubview:(NSView *)view;
@end
@interface NSButton : NSView
- (void)setTitle:(NSString *)title;
- (void)setAction:(SEL)action;
- (void)performClick:(id)sender;
@end
@interface NSArray : NSObject
- (id)objectAtIndex:(NSUInteger)index;
@end
@interface NSWindow : NSObject
- (instancetype)initWithContentRect:(NSRect)rect styleMask:(NSUInteger)style backing:(NSUInteger)backing defer:(BOOL)defer;
- (NSView *)contentView;
- (void)makeKeyAndOrderFront:(id)sender;
- (void)performClose:(id)sender;
- (void)close;
- (BOOL)isVisible;
- (NSWindow *)attachedSheet;
@end
@interface NSAlert : NSObject
- (NSButton *)addButtonWithTitle:(NSString *)title;
- (void)setMessageText:(NSString *)text;
- (NSArray *)buttons;
- (void)beginSheetModalForWindow:(NSWindow *)window completionHandler:(void (^)(NSInteger code))handler;
@end
@interface NSTimer : NSObject
+ (NSTimer *)timerWithTimeInterval:(double)interval target:(id)target selector:(SEL)selector userInfo:(id)info repeats:(BOOL)repeats;
@end
@interface NSRunLoop : NSObject
+ (NSRunLoop *)currentRunLoop;
- (void)addTimer:(NSTimer *)timer forMode:(NSString *)mode;
@end
extern NSString *const NSRunLoopCommonModes;
@interface NSApplication : NSObject
+ (NSApplication *)sharedApplication;
- (BOOL)setActivationPolicy:(NSInteger)policy;
- (void)activateIgnoringOtherApps:(BOOL)flag;
- (void)setDelegate:(id)delegate;
- (BOOL)isRunning;
- (void)run;
- (void)stop:(id)sender;
- (void)terminate:(id)sender;
@end

int printf(const char *, ...);
int fflush(void *);
#define say(...) (printf(__VA_ARGS__), fflush(0))

void (*signal(int number, void (*handler)(int)))(int);
int backtrace(void **into, int most);
void backtrace_symbols_fd(void *const *frames, int count, int file);
void _exit(int status);
// (the alarm that run.sh sets says where the program was when it did not end by itself)
static void stuck(int number) {
    void *frames[64];
    say("stuck\n");
    backtrace_symbols_fd(frames, backtrace(frames, 64), 1);
    _exit(142);
}

static NSAlert *alert;
static NSWindow *window;
static NSObject *held;
static int step;

@interface Window : NSWindow
@end
@implementation Window
- (BOOL)windowShouldClose:(id)sender {
    say("should close: visible %d attached %d held %lu\n", [self isVisible], [self attachedSheet] != 0, [held retainCount]);
    alert = [NSAlert alloc];
    say("allocated\n");
    alert = [alert init];
    say("made\n");
    [alert setMessageText:@"Close Window"];
    [alert addButtonWithTitle:@"Yes"];
    [alert addButtonWithTitle:@"No"];
    say("made the alert\n");
    NSObject *captured = held;
    int number = step;
    [alert beginSheetModalForWindow:self completionHandler:^(NSInteger code) {
      say("handler %ld number %d held %lu attached %d\n", code, number, [captured retainCount], [self attachedSheet] != 0);
      if (code == 1000) {
          [sender close];
          say("closed: visible %d attached %d\n", [self isVisible], [self attachedSheet] != 0);
          [[NSApplication sharedApplication] stop:sender];
          say("stop returned: running %d\n", [[NSApplication sharedApplication] isRunning]);
      }
    }];
    say("begun: held %lu\n", [held retainCount]);
    return 0;
}
@end

@interface App : NSObject
@end
@implementation App
- (void)step:(id)timer {
    step++;
    say("step %d: visible %d attached %d held %lu\n", step, [window isVisible], [window attachedSheet] != 0, [held retainCount]);
    if (step == 1 || step == 3) {
        [window performClose:0];
        say("performClose returned: visible %d attached %d\n", [window isVisible], [window attachedSheet] != 0);
    } else if (step == 2) {
        [[[alert buttons] objectAtIndex:1] performClick:0];
    } else if (step == 4) {
        [[[alert buttons] objectAtIndex:0] performClick:0];
        say("after click: visible %d attached %d running %d\n", [window isVisible], [window attachedSheet] != 0,
            [[NSApplication sharedApplication] isRunning]);
    } else if (step >= 8) {
        [[NSApplication sharedApplication] terminate:0];
    }
}
- (void)applicationDidFinishLaunching:(id)note {
    window = [[Window alloc] initWithContentRect:(NSRect){100, 100, 300, 300} styleMask:15 backing:2 defer:0];
    [window makeKeyAndOrderFront:0];
    held = [[NSObject alloc] init];
    [[NSApplication sharedApplication] activateIgnoringOtherApps:1];
    // (the first alert asks the icon service for its picture; asked for the first time from within
    // performClose: it never got an answer, so ask once here)
    [[[NSAlert alloc] init] release];
    say("warmed\n");
    // (in the common modes, so that a sheet that keeps a loop of its own still lets the steps run)
    NSTimer *timer = [NSTimer timerWithTimeInterval:1.0 target:self selector:@selector(step:) userInfo:0 repeats:1];
    [[NSRunLoop currentRunLoop] addTimer:timer forMode:NSRunLoopCommonModes];
}
@end

int main(void) {
    signal(14, stuck);
    NSApplication *app = [NSApplication sharedApplication];
    [app setActivationPolicy:0];
    [app setDelegate:[[App alloc] init]];
    [app run];
    say("run returned: visible %d\n", [window isVisible]);
    return 0;
}
