// A window covering a screen, as a keyboard cleaner makes it: the screens, a borderless window made for
// one, a text view given an attributed string, a view whose bounds are moved, and the level that covers
// everything. Declares what it uses; needs no SDK header.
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
- (NSString *)accessibilityRole;
- (id)accessibilityValue;
@end
@interface NSString : NSObject
- (const char *)UTF8String;
- (NSUInteger)length;
@end
@interface NSArray : NSObject
- (NSUInteger)count;
- (id)objectAtIndex:(NSUInteger)index;
- (void)enumerateObjectsUsingBlock:(void (^)(id object, NSUInteger index, BOOL *stop))block;
@end
@interface NSDictionary : NSObject
+ (NSDictionary *)dictionaryWithObject:(id)object forKey:(id)key;
@end
@interface NSAttributedString : NSObject
- (instancetype)initWithString:(NSString *)string attributes:(NSDictionary *)attributes;
- (NSString *)string;
- (NSUInteger)length;
@end
@interface NSColor : NSObject
+ (NSColor *)whiteColor;
+ (NSColor *)blackColor;
@end
@interface NSScreen : NSObject
+ (NSArray *)screens;
+ (NSScreen *)mainScreen;
- (NSRect)frame;
- (NSRect)visibleFrame;
- (double)backingScaleFactor;
@end
@interface NSView : NSObject
- (instancetype)initWithFrame:(NSRect)frame;
- (void)addSubview:(NSView *)view;
- (void)setBounds:(NSRect)bounds;
- (NSRect)bounds;
- (NSRect)frame;
- (NSRect)convertRect:(NSRect)rect toView:(NSView *)view;
- (NSArray *)subviews;
- (NSView *)superview;
- (id)window;
@end
@interface NSTextView : NSView
- (void)insertText:(id)text;
- (NSString *)string;
- (void)setDrawsBackground:(BOOL)flag;
- (BOOL)drawsBackground;
- (BOOL)isEditable;
- (BOOL)isSelectable;
- (BOOL)isRichText;
- (NSColor *)textColor;
- (NSColor *)backgroundColor;
@end
@interface NSWindow : NSObject
- (instancetype)initWithContentRect:(NSRect)rect styleMask:(NSUInteger)style backing:(NSUInteger)backing defer:(BOOL)defer screen:(NSScreen *)screen;
- (void)setContentView:(NSView *)view;
- (NSView *)contentView;
- (NSRect)frame;
- (NSInteger)level;
- (void)setLevel:(NSInteger)level;
- (void)setBackgroundColor:(NSColor *)color;
- (NSColor *)backgroundColor;
- (void)makeKeyAndOrderFront:(id)sender;
- (void)display;
- (void)setFrame:(NSRect)frame display:(BOOL)display animate:(BOOL)animate;
- (NSString *)title;
- (NSUInteger)styleMask;
- (BOOL)isOpaque;
- (BOOL)isVisible;
- (BOOL)isKeyWindow;
- (BOOL)canBecomeKeyWindow;
- (id)firstResponder;
@end
@interface NSApplication : NSObject
+ (NSApplication *)sharedApplication;
- (NSArray *)windows;
@end

extern NSString *const NSForegroundColorAttributeName;
int CGShieldingWindowLevel(void);
int CGReleaseAllDisplays(void);
int printf(const char *, ...);

static const char *text(id value) {
    return value == 0 ? "nil" : [[value description] UTF8String];
}

static void rect(const char *name, NSRect r) {
    printf("%s %.17g %.17g %.17g %.17g\n", name, r.x, r.y, r.width, r.height);
}

static void window_state(const char *step, NSWindow *window) {
    printf("%s: level %ld style %lu opaque %d visible %d key %d can %d title [%s]\n", step, [window level],
           [window styleMask], [window isOpaque], [window isVisible], [window isKeyWindow],
           [window canBecomeKeyWindow], [[window title] UTF8String]);
    rect(" frame", [window frame]);
}

int main(void) {
    NSApplication *app = [NSApplication sharedApplication];
    printf("attribute name %s\n", [NSForegroundColorAttributeName UTF8String]);
    printf("shielding level %d\n", CGShieldingWindowLevel());
    NSArray *screens = [NSScreen screens];
    printf("screens %lu\n", [screens count]);
    [screens enumerateObjectsUsingBlock:^(id screen, NSUInteger index, BOOL *stop) {
        printf("screen %lu stop %d main %d\n", index, *stop, screen == [NSScreen mainScreen]);
        rect(" frame", [screen frame]);
        rect(" visible", [screen visibleFrame]);
        printf(" scale %.17g\n", [screen backingScaleFactor]);
    }];
    NSScreen *screen = [screens objectAtIndex:0];
    NSRect full = [screen frame];
    NSWindow *window = [[NSWindow alloc] initWithContentRect:(NSRect){0, 0, 0, 0}
                                                   styleMask:0
                                                     backing:2
                                                       defer:0
                                                      screen:screen];
    window_state("made", window);
    NSDictionary *white = [NSDictionary dictionaryWithObject:[NSColor whiteColor] forKey:NSForegroundColorAttributeName];
    NSAttributedString *letter = [[NSAttributedString alloc] initWithString:@"H" attributes:white];
    printf("attributed [%s] %lu\n", [[letter string] UTF8String], [letter length]);
    NSTextView *textView = [[NSTextView alloc] initWithFrame:full];
    printf("text made: [%s] editable %d selectable %d rich %d draws %d\n", [[textView string] UTF8String],
           [textView isEditable], [textView isSelectable], [textView isRichText], [textView drawsBackground]);
    rect(" frame", [textView frame]);
    [textView insertText:letter];
    printf("text inserted: [%s] color %s\n", [[textView string] UTF8String], text([textView textColor]));
    rect(" frame", [textView frame]);
    [textView setDrawsBackground:0];
    printf("draws %d background %s\n", [textView drawsBackground], text([textView backgroundColor]));
    printf("ax role %s value %s\n", text([textView accessibilityRole]), text([textView accessibilityValue]));
    NSView *view = [[NSView alloc] initWithFrame:full];
    [view addSubview:textView];
    [window setContentView:view];
    rect("content frame", [view frame]);
    rect("content bounds", [view bounds]);
    window_state("with content", window);
    [view setBounds:(NSRect){full.x - 100, full.y - 100, full.width, full.height}];
    rect("moved frame", [view frame]);
    rect("moved bounds", [view bounds]);
    rect("text frame", [textView frame]);
    rect("text in window", [textView convertRect:[textView bounds] toView:0]);
    [window setLevel:CGShieldingWindowLevel()];
    window_state("raised", window);
    [window setBackgroundColor:[NSColor blackColor]];
    printf("background %s\n", text([window backgroundColor]));
    [window makeKeyAndOrderFront:0];
    window_state("ordered", window);
    printf("windows %lu first responder %d\n", [[app windows] count], [window firstResponder] == window);
    [window display];
    [window setFrame:full display:1 animate:1];
    window_state("covering", window);
    rect("content frame", [view frame]);
    rect("content bounds", [view bounds]);
    rect("text in window", [textView convertRect:[textView bounds] toView:0]);
    printf("release %d\n", CGReleaseAllDisplays());
    return 0;
}
