// Who gets an action that has no target: from a button clicked in code and from a slider whose value
// accessibility sets, with the window not shown, shown as a command shows it, and key.
// Declares what it uses; needs no SDK header.
typedef struct {
    double x, y, width, height;
} NSRect;
typedef long NSInteger;
typedef unsigned long NSUInteger;
typedef signed char BOOL;
@class NSString, NSView, NSWindow;
__attribute__((objc_root_class))
@interface NSObject {
    Class isa;
}
+ (instancetype)alloc;
- (instancetype)init;
- (void)setAccessibilityValue:(id)value;
@end
@interface NSNumber : NSObject
+ (NSNumber *)numberWithDouble:(double)value;
@end
@interface NSResponder : NSObject
@end
@interface NSView : NSResponder
- (instancetype)initWithFrame:(NSRect)frame;
- (void)addSubview:(NSView *)view;
@end
@interface NSControl : NSView
- (void)setAction:(SEL)action;
- (void)performClick:(id)sender;
- (id)cell;
@end
@interface NSButton : NSControl
@end
@interface NSSlider : NSControl
@end
@interface NSWindow : NSResponder
- (instancetype)initWithContentRect:(NSRect)rect styleMask:(NSUInteger)mask backing:(NSUInteger)backing defer:(BOOL)flag;
- (NSView *)contentView;
- (void)setDelegate:(id)delegate;
- (void)setIsVisible:(BOOL)flag;
- (void)makeMainWindow;
- (void)makeKeyAndOrderFront:(id)sender;
- (BOOL)makeFirstResponder:(id)responder;
- (BOOL)isKeyWindow;
- (BOOL)isMainWindow;
- (BOOL)isVisible;
@end
@interface NSApplication : NSResponder
+ (NSApplication *)sharedApplication;
- (NSInteger)setActivationPolicy:(NSInteger)policy;
- (void)setDelegate:(id)delegate;
- (void)activateIgnoringOtherApps:(BOOL)flag;
- (void)finishLaunching;
- (BOOL)isActive;
- (BOOL)isRunning;
- (NSWindow *)keyWindow;
- (NSWindow *)mainWindow;
- (void)run;
- (void)stop:(id)sender;
- (void)terminate:(id)sender;
@end
@interface NSObject (Later)
- (void)performSelector:(SEL)selector withObject:(id)object afterDelay:(double)delay;
@end

int printf(const char *, ...);
int fflush(void *);

@interface Content : NSView
@end
@implementation Content
- (void)act:(id)sender {
    printf(" superview got it\n");
}
@end
@interface Window : NSWindow
@end
@implementation Window
- (void)act:(id)sender {
    printf(" window got it\n");
}
@end
@interface WindowDelegate : NSObject
@end
@implementation WindowDelegate
- (void)act:(id)sender {
    printf(" window delegate got it\n");
}
@end
@interface AppDelegate : NSObject
@end
@implementation AppDelegate
- (void)act:(id)sender {
    printf(" app delegate got it\n");
}
@end
static NSApplication *shared;
static NSButton *button;
static NSSlider *slider;

static void send(const char *when, NSWindow *made) {
    printf("%s: visible %d key %d main %d active %d app key %d app main %d\n", when, [made isVisible],
           [made isKeyWindow], [made isMainWindow], [shared isActive], [shared keyWindow] == made,
           [shared mainWindow] == made);
    printf("click\n");
    [button performClick:0];
    printf("set\n");
    [[slider cell] setAccessibilityValue:[NSNumber numberWithDouble:0.5]];
    fflush(0);
}

static Window *build(void) {
    Window *made = [[Window alloc] initWithContentRect:(NSRect){100, 100, 300, 300} styleMask:15 backing:2 defer:0];
    Content *holder = [[Content alloc] initWithFrame:(NSRect){0, 0, 300, 300}];
    button = [[NSButton alloc] initWithFrame:(NSRect){10, 10, 100, 25}];
    slider = [[NSSlider alloc] initWithFrame:(NSRect){10, 50, 200, 20}];
    [button setAction:@selector(act:)];
    [slider setAction:@selector(act:)];
    [holder addSubview:button];
    [holder addSubview:slider];
    [[made contentView] addSubview:holder];
    return made;
}

static id windowDelegate;
static id appDelegate;

@interface Script : NSObject
@end
@implementation Script
- (void)running:(id)made {
    [made makeKeyAndOrderFront:0];
    [shared activateIgnoringOtherApps:1];
    [self performSelector:@selector(activated:) withObject:made afterDelay:2.0];
}
- (void)activated:(id)made {
    send("activated, no delegates", made);
    [made makeFirstResponder:slider];
    send("slider first", made);
    [made setDelegate:windowDelegate];
    [shared setDelegate:appDelegate];
    send("slider first, delegates", made);
    [made makeFirstResponder:0];
    send("window first, delegates", made);
    [shared terminate:0];
}
@end

int main(void) {
    shared = [NSApplication sharedApplication];
    [shared setActivationPolicy:0];
    Window *made = build();
    send("not shown", made);
    windowDelegate = [[WindowDelegate alloc] init];
    appDelegate = [[AppDelegate alloc] init];
    [made setDelegate:windowDelegate];
    send("window delegate only, not key", made);
    [made setDelegate:0];
    [shared setDelegate:appDelegate];
    send("app delegate only, not key", made);
    [shared setDelegate:0];
    [made setIsVisible:1];
    [made makeMainWindow];
    send("shown", made);
    Script *script = [[Script alloc] init];
    [script performSelector:@selector(running:) withObject:made afterDelay:2.0];
    [shared run];
    return 0;
}
