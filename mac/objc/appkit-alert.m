// NSAlert shown as a sheet: what a new one holds, what -beginSheetModalForWindow:completionHandler:
// does before and after a button is pressed, what accessibility reads, and whether the window under
// the sheet still takes clicks. Declares what it uses; needs no SDK header.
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
- (NSString *)description;
- (NSString *)className;
- (NSString *)accessibilityRole;
- (NSString *)accessibilitySubrole;
- (NSString *)accessibilityTitle;
- (id)accessibilityValue;
- (NSString *)accessibilityLabel;
- (id)accessibilityChildren;
- (BOOL)accessibilityPerformPress;
@end
@interface NSString : NSObject
- (const char *)UTF8String;
@end
@interface NSArray : NSObject
- (NSUInteger)count;
- (id)objectAtIndex:(NSUInteger)index;
@end
@interface NSView : NSObject
- (instancetype)initWithFrame:(NSRect)frame;
- (void)addSubview:(NSView *)view;
- (NSRect)frame;
@end
@interface NSButton : NSView
+ (instancetype)buttonWithTitle:(NSString *)title target:(id)target action:(SEL)action;
- (NSString *)title;
- (NSString *)keyEquivalent;
- (NSInteger)tag;
- (BOOL)isEnabled;
- (void)performClick:(id)sender;
- (id)cell;
@end
@interface NSWindow : NSObject
- (instancetype)initWithContentRect:(NSRect)rect styleMask:(NSUInteger)style backing:(NSUInteger)backing defer:(BOOL)defer;
- (NSView *)contentView;
- (void)makeKeyAndOrderFront:(id)sender;
- (void)performClose:(id)sender;
- (BOOL)isKeyWindow;
- (BOOL)isMainWindow;
- (BOOL)isVisible;
- (BOOL)isSheet;
- (NSWindow *)sheetParent;
- (NSWindow *)attachedSheet;
- (NSString *)title;
- (NSInteger)windowNumber;
- (void)sendEvent:(id)event;
@end
@interface NSEvent : NSObject
+ (NSEvent *)mouseEventWithType:(NSUInteger)type location:(NSPoint)location modifierFlags:(NSUInteger)flags timestamp:(double)time windowNumber:(NSInteger)number context:(id)context eventNumber:(NSInteger)event clickCount:(NSInteger)clicks pressure:(float)pressure;
@end
@interface NSAlert : NSObject
- (NSString *)messageText;
- (NSString *)informativeText;
- (NSUInteger)alertStyle;
- (void)setMessageText:(NSString *)text;
- (void)setInformativeText:(NSString *)text;
- (void)setAlertStyle:(NSUInteger)style;
- (NSButton *)addButtonWithTitle:(NSString *)title;
- (NSArray *)buttons;
- (NSWindow *)window;
- (void)beginSheetModalForWindow:(NSWindow *)window completionHandler:(void (^)(NSInteger code))handler;
@end
@interface NSTimer : NSObject
+ (NSTimer *)scheduledTimerWithTimeInterval:(double)interval target:(id)target selector:(SEL)selector userInfo:(id)info repeats:(BOOL)repeats;
@end
@interface NSApplication : NSObject
+ (NSApplication *)sharedApplication;
- (BOOL)setActivationPolicy:(NSInteger)policy;
- (void)activateIgnoringOtherApps:(BOOL)flag;
- (void)setDelegate:(id)delegate;
- (void)postEvent:(id)event atStart:(BOOL)start;
- (NSWindow *)keyWindow;
- (void)run;
- (void)terminate:(id)sender;
@end

int printf(const char *, ...);
int fflush(void *);
// every line is written at once, so that a step that never returns still shows how far it got
#define say(...) (printf(__VA_ARGS__), fflush(0))

static const char *text(id value) {
    return value == 0 ? "nil" : [[value description] UTF8String];
}

static void walk(id element, int depth) {
    say("%*s%s role %s subrole %s title [%s] value [%s] label [%s]\n", depth * 2, "", [[element className] UTF8String],
           text([element accessibilityRole]), text([element accessibilitySubrole]), text([element accessibilityTitle]),
           text([element accessibilityValue]), text([element accessibilityLabel]));
    NSArray *children = [element accessibilityChildren];
    for (NSUInteger at = 0; depth < 4 && at < [children count]; at++) {
        walk([children objectAtIndex:at], depth + 1);
    }
}

@interface App : NSObject {
    NSWindow *window;
    NSButton *behind;
    NSAlert *alert;
    int step;
}
@end

@implementation App
- (void)state:(const char *)when {
    NSWindow *sheet = [window attachedSheet];
    NSApplication *app = [NSApplication sharedApplication];
    say("%s: attached %d of alert %d key %s window key %d main %d\n", when, sheet != 0,
           sheet != 0 && sheet == [alert window], [app keyWindow] == window ? "window" : [app keyWindow] == sheet ? "sheet" : "other",
           [window isKeyWindow], [window isMainWindow]);
    if (sheet != 0) {
        say("  sheet %d parent %d visible %d title [%s]\n", [sheet isSheet], [sheet sheetParent] == window,
               [sheet isVisible], [[sheet title] UTF8String]);
    }
    fflush(0);
}
- (void)behindPressed:(id)sender {
    say("behind pressed\n");
}
- (void)show:(NSString *)message {
    alert = [[NSAlert alloc] init];
    say("new: message [%s] informative [%s] style %lu buttons %lu\n", [[alert messageText] UTF8String],
           [[alert informativeText] UTF8String], [alert alertStyle], [[alert buttons] count]);
    if (message != 0) {
        [alert setMessageText:@"Message"];
        [alert setInformativeText:message];
        [alert setAlertStyle:2];
        NSButton *ok = [alert addButtonWithTitle:@"OK"];
        NSButton *cancel = [alert addButtonWithTitle:@"Cancel"];
        say("added: [%s] tag %ld key %lu, [%s] tag %ld\n", [[ok title] UTF8String], [ok tag],
               (unsigned long)[[ok keyEquivalent] UTF8String][0], [[cancel title] UTF8String], [cancel tag]);
    }
    [alert beginSheetModalForWindow:window completionHandler:^(NSInteger code) {
      say("handler %ld attached %d\n", code, [window attachedSheet] != 0);
      fflush(0);
    }];
    say("begun: buttons %lu\n", [[alert buttons] count]);
    if ([[alert buttons] count] > 0) {
        NSButton *first = [[alert buttons] objectAtIndex:0];
        say("first [%s] tag %ld enabled %d\n", [[first title] UTF8String], [first tag], [first isEnabled]);
    }
    [self state:"after begin"];
}
- (void)clickBehind {
    NSRect at = [behind frame];
    NSPoint point = {at.x + at.width / 2, at.y + at.height / 2};
    NSEvent *down = [NSEvent mouseEventWithType:1 location:point modifierFlags:0 timestamp:0 windowNumber:[window windowNumber] context:0 eventNumber:0 clickCount:1 pressure:1];
    NSEvent *up = [NSEvent mouseEventWithType:2 location:point modifierFlags:0 timestamp:0 windowNumber:[window windowNumber] context:0 eventNumber:0 clickCount:1 pressure:0];
    [[NSApplication sharedApplication] postEvent:up atStart:0];
    [window sendEvent:down];
}
- (void)step:(id)timer {
    step++;
    say("step %d\n", step);
    if (step == 1) {
        say("click behind with no sheet\n");
        [self clickBehind];
        [self show:@"Hello, World!"];
    } else if (step == 2) {
        [self state:"later"];
        walk([window attachedSheet], 0);
        say("click behind the sheet\n");
        [self clickBehind];
        say("performClick behind the sheet\n");
        [behind performClick:0];
        say("press behind the sheet %d\n", [behind accessibilityPerformPress]);
        say("close behind the sheet\n");
        [window performClose:0];
        say("visible %d\n", [window isVisible]);
        [self state:"still"];
    } else if (step == 3) {
        say("press second\n");
        [[[alert buttons] objectAtIndex:1] performClick:0];
        [self state:"after press"];
    } else if (step == 4) {
        [self state:"later"];
        [self show:0];
    } else if (step == 5) {
        walk([window attachedSheet], 0);
        say("press first\n");
        say("answered %d\n", [[[alert buttons] objectAtIndex:0] accessibilityPerformPress]);
        [self state:"after press"];
    } else if (step == 6) {
        [self state:"later"];
        [[NSApplication sharedApplication] terminate:0];
    }
    fflush(0);
}
- (void)applicationDidFinishLaunching:(id)note {
    window = [[NSWindow alloc] initWithContentRect:(NSRect){100, 100, 300, 300} styleMask:15 backing:2 defer:0];
    behind = [NSButton buttonWithTitle:@"Behind" target:self action:@selector(behindPressed:)];
    [[window contentView] addSubview:behind];
    [window makeKeyAndOrderFront:0];
    say("launched\n");
    [[NSApplication sharedApplication] activateIgnoringOtherApps:1];
    [NSTimer scheduledTimerWithTimeInterval:1.0 target:self selector:@selector(step:) userInfo:0 repeats:1];
}
@end

int main(void) {
    NSApplication *app = [NSApplication sharedApplication];
    [app setActivationPolicy:0];
    [app setDelegate:[[App alloc] init]];
    [app run];
    return 0;
}
