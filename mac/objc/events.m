// Where AppKit puts the controls of the first application and what a click and typing do to them:
// the frames the factories choose, which view a point hits, and the text and actions that synthetic
// mouse and key events leave behind. Declares what it uses; needs no SDK header.
typedef struct {
    double x, y;
} NSPoint;
typedef struct {
    double x, y, width, height;
} NSRect;
typedef long NSInteger;
typedef unsigned long NSUInteger;
typedef signed char BOOL;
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
@interface NSView : NSObject
- (instancetype)initWithFrame:(NSRect)frame;
- (NSRect)frame;
- (NSView *)hitTest:(NSPoint)point;
- (void)addSubview:(NSView *)view;
@end
@interface NSControl : NSView
- (NSString *)stringValue;
- (void)setStringValue:(NSString *)value;
@end
@interface NSTextField : NSControl
+ (instancetype)labelWithString:(NSString *)text;
- (id)currentEditor;
@end
@interface NSButton : NSControl
+ (instancetype)buttonWithTitle:(NSString *)title target:(id)target action:(SEL)action;
@end
@interface NSEvent : NSObject
+ (NSEvent *)mouseEventWithType:(NSUInteger)type location:(NSPoint)location modifierFlags:(NSUInteger)flags timestamp:(double)time windowNumber:(NSInteger)number context:(id)context eventNumber:(NSInteger)event clickCount:(NSInteger)clicks pressure:(float)pressure;
+ (NSEvent *)keyEventWithType:(NSUInteger)type location:(NSPoint)location modifierFlags:(NSUInteger)flags timestamp:(double)time windowNumber:(NSInteger)number context:(id)context characters:(NSString *)characters charactersIgnoringModifiers:(NSString *)plain isARepeat:(BOOL)repeat keyCode:(unsigned short)code;
@end
@interface NSWindow : NSObject
- (instancetype)initWithContentRect:(NSRect)rect styleMask:(NSUInteger)style backing:(NSUInteger)backing defer:(BOOL)defer;
- (NSView *)contentView;
- (NSRect)frame;
- (NSInteger)windowNumber;
- (void)makeKeyAndOrderFront:(id)sender;
- (BOOL)isKeyWindow;
- (id)firstResponder;
- (void)sendEvent:(NSEvent *)event;
@end
@interface NSApplication : NSObject
+ (NSApplication *)sharedApplication;
- (BOOL)setActivationPolicy:(NSInteger)policy;
- (void)activateIgnoringOtherApps:(BOOL)flag;
- (void)setDelegate:(id)delegate;
- (void)postEvent:(NSEvent *)event atStart:(BOOL)start;
- (void)run;
- (void)terminate:(id)sender;
@end

int printf(const char *, ...);
int fflush(void *);

@interface App : NSObject {
    NSWindow *window;
    NSTextField *input;
    NSTextField *output;
    NSButton *button;
}
@end

@implementation App
- (void)rect:(const char *)name of:(NSRect)rect {
    printf("%s %g %g %g %g\n", name, rect.x, rect.y, rect.width, rect.height);
}
- (const char *)name:(id)view {
    if (view == 0) return "nil";
    if (view == input) return "input";
    if (view == output) return "output";
    if (view == button) return "button";
    if (view == [window contentView]) return "content";
    if (view == window) return "window";
    if (view == [input currentEditor]) return "editor";
    return "other";
}
- (void)hit:(double)x at:(double)y {
    printf("hit %g %g %s\n", x, y, [self name:[[window contentView] hitTest:(NSPoint){x, y}]]);
}
- (void)click:(double)x at:(double)y {
    NSApplication *app = [NSApplication sharedApplication];
    NSPoint point = {x, y};
    NSEvent *down = [NSEvent mouseEventWithType:1 location:point modifierFlags:0 timestamp:0 windowNumber:[window windowNumber] context:0 eventNumber:0 clickCount:1 pressure:1];
    NSEvent *up = [NSEvent mouseEventWithType:2 location:point modifierFlags:0 timestamp:0 windowNumber:[window windowNumber] context:0 eventNumber:0 clickCount:1 pressure:0];
    [app postEvent:up atStart:0];
    [window sendEvent:down];
    printf("click %g %g first %s value [%s]\n", x, y, [self name:[window firstResponder]], [[input stringValue] UTF8String]);
    fflush(0);
}
- (void)type:(NSString *)text code:(unsigned short)code {
    NSPoint point = {0, 0};
    NSEvent *down = [NSEvent keyEventWithType:10 location:point modifierFlags:0 timestamp:0 windowNumber:[window windowNumber] context:0 characters:text charactersIgnoringModifiers:text isARepeat:0 keyCode:code];
    [window sendEvent:down];
    printf("key %u value [%s] output [%s]\n", code, [[input stringValue] UTF8String], [[output stringValue] UTF8String]);
    fflush(0);
}
- (void)convert:(id)sender {
    printf("convert\n");
    [output setStringValue:[input stringValue]];
}
- (void)applicationDidFinishLaunching:(id)note {
    window = [[NSWindow alloc] initWithContentRect:(NSRect){0, 0, 320, 120} styleMask:3 backing:2 defer:0];
    input = [[NSTextField alloc] initWithFrame:(NSRect){20, 70, 280, 24}];
    output = [NSTextField labelWithString:@""];
    button = [NSButton buttonWithTitle:@"Convert" target:self action:@selector(convert:)];
    [[window contentView] addSubview:input];
    [[window contentView] addSubview:button];
    [[window contentView] addSubview:output];
    [window makeKeyAndOrderFront:0];
    [[NSApplication sharedApplication] activateIgnoringOtherApps:1];
    [self rect:"window" of:[window frame]];
    [self rect:"content" of:[[window contentView] frame]];
    [self rect:"input" of:[input frame]];
    [self rect:"button" of:[button frame]];
    [self rect:"output" of:[output frame]];
    printf("key window %d first %s\n", [window isKeyWindow], [self name:[window firstResponder]]);
    double points[][2] = {{1, 1}, {5, 5}, {20, 10}, {42, 16}, {60, 20}, {160, 82}, {200, 40}, {319, 119}, {330, 10}};
    for (int i = 0; i < 9; i++) [self hit:points[i][0] at:points[i][1]];
    fflush(0);
    [self click:160 at:82];
    [self type:@"a" code:0];
    [self type:@"b" code:11];
    [self type:@" " code:49];
    [self type:@"C" code:8];
    [self click:40 at:16];
    [self click:160 at:82];
    [self type:@"d" code:2];
    [self type:@"\x7f" code:51];
    [self type:@"\r" code:36];
    [self click:200 at:40];
    [[NSApplication sharedApplication] terminate:0];
}
@end

int main(void) {
    @autoreleasepool {
        NSApplication *app = [NSApplication sharedApplication];
        [app setActivationPolicy:0];
        App *delegate = [[App alloc] init];
        [app setDelegate:delegate];
        [app run];
    }
    return 0;
}
