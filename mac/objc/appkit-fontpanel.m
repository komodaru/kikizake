// The font manager and its panel, as an application choosing a label's font uses them. Declares what
// it uses; needs no SDK header.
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
@end
@interface NSString : NSObject
- (const char *)UTF8String;
@end
@interface NSColor : NSObject
@end
@interface NSFont : NSObject
+ (NSFont *)fontWithName:(NSString *)name size:(double)size;
- (NSString *)fontName;
- (NSString *)familyName;
- (NSString *)displayName;
- (double)pointSize;
@end
@interface NSDate : NSObject
+ (NSDate *)dateWithTimeIntervalSinceNow:(double)seconds;
@end
@interface NSRunLoop : NSObject
+ (NSRunLoop *)currentRunLoop;
- (void)runUntilDate:(NSDate *)date;
@end
@interface NSApplication : NSObject
+ (NSApplication *)sharedApplication;
@end
@interface NSWindow : NSObject
- (instancetype)initWithContentRect:(NSRect)rect styleMask:(unsigned long)style backing:(unsigned long)backing defer:(signed char)flag;
- (void)setIsVisible:(signed char)flag;
- (signed char)isVisible;
- (NSString *)title;
- (void)makeMainWindow;
@end
@interface NSTextField : NSObject
- (instancetype)initWithFrame:(NSRect)frame;
- (NSFont *)font;
- (void)setFont:(NSFont *)font;
- (NSColor *)textColor;
@end
@interface NSFontPanel : NSWindow
@end
@interface NSFontManager : NSObject
+ (NSFontManager *)sharedFontManager;
- (void)setSelectedFont:(NSFont *)font isMultiple:(signed char)flag;
- (NSFont *)selectedFont;
- (signed char)isMultiple;
- (void)orderFrontFontPanel:(id)sender;
- (NSFontPanel *)fontPanel:(signed char)create;
- (NSFont *)convertFont:(NSFont *)font;
- (SEL)action;
- (id)target;
- (signed char)sendAction;
@end
const char *sel_getName(SEL);
int printf(const char *, ...);
int fflush(void *);
#define say(...) (printf(__VA_ARGS__), fflush(0))

static const char *text(id object) { return object ? [[object description] UTF8String] : "nil"; }

static void font(const char *what, NSFont *f) {
    if (!f) { say("%s nil\n", what); return; }
    say("%s name %s family %s display %s size %g\n", what, [[f fontName] UTF8String],
        [[f familyName] UTF8String], [[f displayName] UTF8String], [f pointSize]);
}

@interface Window : NSWindow
@end
@implementation Window
- (void)changeFont:(id)sender {
    say("changeFont %s\n", [[sender className] UTF8String]);
    font("selected", [(NSFontManager *)sender selectedFont]);
}
@end

static void turn(void) {
    [[NSRunLoop currentRunLoop] runUntilDate:[NSDate dateWithTimeIntervalSinceNow:0.5]];
}

int main(void) {
    [NSApplication sharedApplication];
    NSTextField *label = [[NSTextField alloc] initWithFrame:(NSRect){10, 10, 380, 345}];
    Window *window = [[Window alloc] initWithContentRect:(NSRect){100, 100, 400, 400} styleMask:15 backing:2 defer:0];
    [window setIsVisible:1];
    [window makeMainWindow];
    font("label", [label font]);
    say("text color %s\n", text([label textColor]));
    font("helvetica", [NSFont fontWithName:(NSString *)@"Helvetica" size:18]);
    font("unknown", [NSFont fontWithName:(NSString *)@"NoSuchFont" size:18]);
    NSFontManager *manager = [NSFontManager sharedFontManager];
    say("same %d target %s action %s\n", manager == [NSFontManager sharedFontManager],
        text([manager target]), sel_getName([manager action]));
    font("before", [manager selectedFont]);
    say("panel %d\n", [manager fontPanel:0] != 0);
    [manager setSelectedFont:[label font] isMultiple:0];
    font("after", [manager selectedFont]);
    say("multiple %d\n", [manager isMultiple]);
    font("convert", [manager convertFont:[label font]]);
    [manager orderFrontFontPanel:window];
    NSFontPanel *panel = [manager fontPanel:0];
    say("panel %d class %s title %s visible %d\n", panel != 0, panel ? [[panel className] UTF8String] : "nil",
        panel ? text([panel title]) : "nil", [panel isVisible]);
    turn();
    say("send %d\n", [manager sendAction]);
    [label setFont:[NSFont fontWithName:(NSString *)@"Helvetica" size:18]];
    font("set", [label font]);
    return 0;
}
