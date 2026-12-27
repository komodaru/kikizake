// What -makeFirstResponder: answers and where typing goes after it. Declares what it uses; needs
// no SDK header.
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
- (BOOL)makeFirstResponder:(id)responder;
- (void)setIsVisible:(BOOL)visible;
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
    NSTextField *one;
    NSTextField *two;
    NSTextField *label;
}
@end

@implementation App
- (const char *)name:(id)view {
    if (view == 0) return "nil";
    if (view == one) return "one";
    if (view == two) return "two";
    if (view == label) return "label";
    if (view == window) return "window";
    if (view == [window contentView]) return "content";
    if (view == [one currentEditor]) return "editor of one";
    if (view == [two currentEditor]) return "editor of two";
    return "other";
}
- (void)show:(const char *)step {
    printf("%s: first %s one [%s] editing %d two [%s] editing %d\n", step, [self name:[window firstResponder]], [[one stringValue] UTF8String], [one currentEditor] != 0, [[two stringValue] UTF8String], [two currentEditor] != 0);
    fflush(0);
}
- (void)focus:(id)view named:(const char *)name {
    BOOL made = [window makeFirstResponder:view];
    printf("make first %s: %d\n", name, made);
    [self show:" after"];
}
- (void)type:(NSString *)text code:(unsigned short)code {
    NSPoint point = {0, 0};
    NSEvent *down = [NSEvent keyEventWithType:10 location:point modifierFlags:0 timestamp:0 windowNumber:[window windowNumber] context:0 characters:text charactersIgnoringModifiers:text isARepeat:0 keyCode:code];
    [window sendEvent:down];
    printf("key %u\n", code);
    [self show:" after"];
}
- (void)applicationDidFinishLaunching:(id)note {
    [[NSApplication sharedApplication] activateIgnoringOtherApps:1];
    [window makeKeyAndOrderFront:0];
    printf("key window %d\n", [window isKeyWindow]);
    [self show:"launched"];
    [self type:@"a" code:0];
    [self type:@"b" code:11];
    [self focus:one named:"one"];
    [self type:@"c" code:8];
    [self focus:one named:"one again"];
    [self type:@"d" code:2];
    [self focus:two named:"two"];
    [two setStringValue:@"set while editing"];
    [self show:"set"];
    [self type:@"e" code:14];
    [self focus:one named:"one"];
    [one setStringValue:@""];
    [self show:"emptied"];
    [self type:@"f" code:3];
    [self focus:label named:"label"];
    [self type:@"g" code:5];
    [self focus:0 named:"nil"];
    [self type:@"h" code:4];
    [self focus:two named:"two"];
    [self focus:[window contentView] named:"content"];
    [self focus:window named:"window"];
    [[NSApplication sharedApplication] terminate:0];
}
- (void)setUp {
    one = [[NSTextField alloc] initWithFrame:(NSRect){10, 70, 100, 20}];
    [one setStringValue:@"textBox1"];
    two = [[NSTextField alloc] initWithFrame:(NSRect){10, 40, 100, 20}];
    [two setStringValue:@"textBox2"];
    label = [NSTextField labelWithString:@"label"];
    window = [[NSWindow alloc] initWithContentRect:(NSRect){0, 0, 320, 120} styleMask:3 backing:2 defer:0];
    [[window contentView] addSubview:one];
    [[window contentView] addSubview:two];
    [[window contentView] addSubview:label];
    [self show:"added"];
    [self focus:two named:"two before visible"];
    [window setIsVisible:1];
    [self show:"visible"];
}
@end

int main(void) {
    @autoreleasepool {
        NSApplication *app = [NSApplication sharedApplication];
        [app setActivationPolicy:0];
        App *delegate = [[App alloc] init];
        [delegate setUp];
        [app setDelegate:delegate];
        [app run];
    }
    return 0;
}
