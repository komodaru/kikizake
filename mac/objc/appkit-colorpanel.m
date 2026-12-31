// The shared colour panel: what it says of itself, when changeColor: is sent, and what it holds.
// Declares what it uses; needs no SDK header.
typedef struct { double x, y, width, height; } NSRect;
@class NSString, NSArray;
__attribute__((objc_root_class))
@interface NSObject {
    Class isa;
}
+ (instancetype)alloc;
- (instancetype)init;
- (NSString *)description;
- (NSString *)className;
- (signed char)respondsToSelector:(SEL)selector;
- (id)performSelector:(SEL)selector;
@end
@interface NSString : NSObject
- (const char *)UTF8String;
@end
@interface NSArray : NSObject
- (unsigned long)count;
- (id)objectAtIndex:(unsigned long)index;
@end
@interface NSColor : NSObject
+ (NSColor *)redColor;
+ (NSColor *)blueColor;
+ (NSColor *)colorWithSRGBRed:(double)r green:(double)g blue:(double)b alpha:(double)a;
@end
@interface NSDate : NSObject
+ (NSDate *)dateWithTimeIntervalSinceNow:(double)seconds;
@end
@interface NSRunLoop : NSObject
+ (NSRunLoop *)currentRunLoop;
- (void)runUntilDate:(NSDate *)date;
@end
@interface NSView : NSObject
- (NSArray *)subviews;
- (signed char)isHidden;
@end
@interface NSApplication : NSObject
+ (NSApplication *)sharedApplication;
- (signed char)setActivationPolicy:(long)policy;
- (void)finishLaunching;
- (signed char)isActive;
- (signed char)sendAction:(SEL)action to:(id)target from:(id)sender;
- (void)activateIgnoringOtherApps:(signed char)flag;
@end
@interface NSWindow : NSObject
- (instancetype)initWithContentRect:(NSRect)rect styleMask:(unsigned long)style backing:(unsigned long)backing defer:(signed char)flag;
- (NSColor *)backgroundColor;
- (void)setBackgroundColor:(NSColor *)color;
- (void)setIsVisible:(signed char)flag;
- (signed char)isVisible;
- (signed char)isKeyWindow;
- (NSString *)title;
- (NSView *)contentView;
- (void)makeMainWindow;
- (void)makeKeyAndOrderFront:(id)sender;
- (void)close;
@end
@interface NSColorPanel : NSWindow
+ (NSColorPanel *)sharedColorPanel;
+ (signed char)sharedColorPanelExists;
- (void)setMode:(long)mode;
- (void)setTarget:(id)target;
- (void)setAction:(SEL)action;
- (NSColor *)color;
- (void)setColor:(NSColor *)color;
@end
int printf(const char *, ...);
int fflush(void *);
#define say(...) (printf(__VA_ARGS__), fflush(0))

static const char *text(id object) { return object ? [[object description] UTF8String] : "nil"; }

@interface NSControl : NSView
- (double)doubleValue;
- (void)setDoubleValue:(double)value;
- (double)minValue;
- (double)maxValue;
- (NSString *)stringValue;
- (void)setStringValue:(NSString *)value;
- (SEL)action;
- (signed char)sendAction:(SEL)action to:(id)target;
- (id)target;
@end
@interface NSTextField : NSControl
- (instancetype)initWithFrame:(NSRect)frame;
- (NSColor *)textColor;
@end
@interface Window : NSWindow
@end
@implementation Window
- (void)changeColor:(id)sender {
    say("changeColor %s %s\n", [[sender className] UTF8String], text([(NSColorPanel *)sender color]));
}
@end

static void turn(void) {
    [[NSRunLoop currentRunLoop] runUntilDate:[NSDate dateWithTimeIntervalSinceNow:0.5]];
}

static NSControl *slider;
static NSControl *fields[16];
static unsigned fieldCount;
static void find(NSView *view) {
    NSArray *children = [view subviews];
    for (unsigned long i = 0; i < [children count]; i++) {
        NSView *child = [children objectAtIndex:i];
        const char *name = [[child className] UTF8String];
        const char *want = "NSColorPickerSelectingTextField";
        int j = 0;
        while (want[j] && name[j] == want[j]) j++;
        if (!want[j] && !name[j] && fieldCount < 16)
            fields[fieldCount++] = (NSControl *)child;
        find(child);
    }
}
static void values(NSView *view, const char *what) {
    fieldCount = 0;
    find(view);
    say("%s fields", what);
    for (unsigned i = 0; i < fieldCount; i++)
        say(" %s", text([fields[i] stringValue]));
    say("\n");
}
static void dump(NSView *view, int depth) {
    NSArray *children = [view subviews];
    for (unsigned long i = 0; i < [children count] && depth < 14; i++) {
        NSView *child = [children objectAtIndex:i];
        say("%*s%s", depth * 2 + 2, "", [[child className] UTF8String]);
        if ([child respondsToSelector:@selector(title)])
            say(" title %s", text([child performSelector:@selector(title)]));
        if (!slider && [[child className] UTF8String][2] == 'C' && [child respondsToSelector:@selector(minValue)])
            slider = (NSControl *)child;
        if ([child isHidden])
            say(" hidden");
        if ([child respondsToSelector:@selector(minValue)])
            say(" value %g in %g..%g", [(NSControl *)child doubleValue], [(NSControl *)child minValue], [(NSControl *)child maxValue]);
        else if ([child respondsToSelector:@selector(stringValue)])
            say(" string %s", text([(NSControl *)child stringValue]));
        say("\n");
        dump(child, depth + 1);
    }
}

int main(void) {
    NSApplication *app = [NSApplication sharedApplication];
    Window *window = [[Window alloc] initWithContentRect:(NSRect){100, 100, 300, 300} styleMask:15 backing:2 defer:0];
    say("exists %d\n", [NSColorPanel sharedColorPanelExists]);
    NSColorPanel *panel = [NSColorPanel sharedColorPanel];
    say("exists %d same %d\n", [NSColorPanel sharedColorPanelExists], panel == [NSColorPanel sharedColorPanel]);
    say("class %s title %s visible %d\n", [[panel className] UTF8String], text([panel title]), [panel isVisible]);
    say("color %s\n", text([panel color]));
    [window setIsVisible:1];
    [window makeMainWindow];
    [panel setIsVisible:1];
    say("shown %d key %d\n", [panel isVisible], [panel isKeyWindow]);
    [panel setColor:[window backgroundColor]];
    say("set background %s\n", text([panel color]));
    [panel setColor:[NSColor redColor]];
    say("set red %s\n", text([panel color]));
    turn();
    say("turned\n");
    [app setActivationPolicy:0];
    [app finishLaunching];
    [app activateIgnoringOtherApps:1];
    [window makeKeyAndOrderFront:0];
    turn();
    say("window key %d\n", [window isKeyWindow]);
    [panel setColor:[NSColor blueColor]];
    say("set blue %s\n", text([panel color]));
    turn();
    [panel setColor:[NSColor blueColor]];
    say("set blue again\n");
    [panel setColor:[NSColor colorWithSRGBRed:0.25 green:0.5 blue:0.75 alpha:1]];
    say("set srgb %s\n", text([panel color]));
    turn();
    say("contents\n");
    dump([panel contentView], 0);
    say("active %d\n", [app isActive]);
    say("send to chain %d\n", [app sendAction:@selector(changeColor:) to:0 from:panel]);
    say("rgb mode\n");
    [panel setMode:1];
    turn();
    slider = 0;
    dump([panel contentView], 0);
    say("own target\n");
    [panel setTarget:window];
    [panel setAction:@selector(changeColor:)];
    [panel setColor:[NSColor redColor]];
    turn();
    say("set\n");
    if (slider) {
        [slider setDoubleValue:[slider maxValue] / 2];
        say("slider %g sent %d\n", [slider doubleValue], [slider sendAction:[slider action] to:[slider target]]);
        turn();
        say("color %s\n", text([panel color]));
    }
    [panel setColor:[window backgroundColor]];
    turn();
    values([panel contentView], "background");
    [panel setColor:[NSColor redColor]];
    turn();
    values([panel contentView], "red");
    /* (the hex field, the one showing six digits) */
    for (unsigned i = 0; i < fieldCount; i++) {
        const char *shown = text([fields[i] stringValue]);
        int digits = 0;
        while (shown[digits]) digits++;
        if (digits == 6) {
            [fields[i] setStringValue:(NSString *)@"00ff80"];
            say("typed sent %d\n", [fields[i] sendAction:[fields[i] action] to:[fields[i] target]]);
            turn();
            say("color %s\n", text([panel color]));
            values([panel contentView], "after");
            [fields[i] setStringValue:(NSString *)@"zz"];
            [fields[i] sendAction:[fields[i] action] to:[fields[i] target]];
            turn();
            say("color %s\n", text([panel color]));
            values([panel contentView], "after junk");
            break;
        }
    }
    NSTextField *label = [[NSTextField alloc] initWithFrame:(NSRect){10, 10, 100, 20}];
    [panel setColor:[label textColor]];
    turn();
    say("text %s\n", text([panel color]));
    values([panel contentView], "text");
    [panel close];
    say("closed %d color %s\n", [panel isVisible], text([panel color]));
    return 0;
}
