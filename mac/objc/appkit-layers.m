// NSImageView, NSColor's named colours, a view's layer and a tab view with its tabs at the bottom, as the
// PictureBox and ColoredTabPages examples of a Cocoa sample use them.
// Declares what it uses; needs no SDK header.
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
- (BOOL)respondsToSelector:(SEL)selector;
- (id)accessibilityAttributeValue:(NSString *)attribute;
- (void)accessibilityPerformAction:(NSString *)action;
- (NSString *)accessibilityRoleDescription;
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
- (NSArray *)subviews;
- (NSView *)superview;
@end
@interface NSColor : NSObject
+ (NSColor *)redColor;
+ (NSColor *)greenColor;
+ (NSColor *)blueColor;
+ (NSColor *)yellowColor;
+ (NSColor *)colorWithRed:(double)r green:(double)g blue:(double)b alpha:(double)a;
- (const void *)CGColor;
@end
@interface CALayer : NSObject
- (void)setBackgroundColor:(const void *)color;
- (const void *)backgroundColor;
@end
@interface NSView (Layer)
- (void)setWantsLayer:(BOOL)wants;
- (BOOL)wantsLayer;
- (CALayer *)layer;
@end
@interface NSImage : NSObject
+ (NSImage *)imageNamed:(NSString *)name;
@end
@interface NSImageView : NSView
- (NSImage *)image;
- (void)setImage:(NSImage *)image;
- (NSUInteger)imageFrameStyle;
- (void)setImageFrameStyle:(NSUInteger)style;
- (BOOL)isEditable;
@end
@interface NSTabViewItem : NSObject
- (NSString *)label;
- (void)setLabel:(NSString *)label;
- (NSView *)view;
- (NSUInteger)tabState;
@end
@interface NSTabView : NSView
- (void)insertTabViewItem:(NSTabViewItem *)item atIndex:(NSInteger)index;
- (NSUInteger)tabViewType;
- (NSUInteger)tabPosition;
- (void)setTabPosition:(NSUInteger)position;
@end
@interface NSWindow : NSObject
- (instancetype)initWithContentRect:(NSRect)rect styleMask:(NSUInteger)style backing:(NSUInteger)backing defer:(BOOL)defer;
- (NSView *)contentView;
- (void)setIsVisible:(BOOL)visible;
@end
@interface NSApplication : NSObject
+ (NSApplication *)sharedApplication;
@end

int printf(const char *, ...);
int fflush(void *);
#define say(...) (printf(__VA_ARGS__), fflush(0))

static const char *text(id value) {
    return value == 0 ? "nil" : [[value description] UTF8String];
}

// (a tab group's value is its selected item, whose description holds an address that changes every run)
static const char *valued(id value) {
    if ([value respondsToSelector:@selector(tabState)]) {
        return [[value label] UTF8String];
    }
    return text(value);
}

// (a tab view's items are not views: they answer only the older, attribute-named questions)
static void walk(id element, int depth) {
    if (![element respondsToSelector:@selector(accessibilityRole)]) {
        say("%*s%s role %s title [%s] value [%s] description [%s]\n", depth * 2, "", [[element className] UTF8String],
            text([element accessibilityAttributeValue:@"AXRole"]), text([element accessibilityAttributeValue:@"AXTitle"]),
            text([element accessibilityAttributeValue:@"AXValue"]), text([element accessibilityAttributeValue:@"AXDescription"]));
        return;
    }
    say("%*s%s role %s subrole %s title [%s] value [%s] label [%s]\n", depth * 2, "", [[element className] UTF8String],
           text([element accessibilityRole]), text([element accessibilitySubrole]), text([element accessibilityTitle]),
           valued([element accessibilityValue]), text([element accessibilityLabel]));
    NSArray *children = [element accessibilityChildren];
    for (NSUInteger at = 0; depth < 4 && at < [children count]; at++) {
        walk([children objectAtIndex:at], depth + 1);
    }
}

int main(void) {
    [NSApplication sharedApplication];
    NSImage *missing = [NSImage imageNamed:@"Logo.png"];
    say("image named: %d\n", missing != 0);
    NSImageView *picture = [[NSImageView alloc] initWithFrame:(NSRect){10, 10, 280, 280}];
    say("picture made: image %d style %lu editable %d subviews %lu\n", [picture image] != 0, [picture imageFrameStyle], [picture isEditable],
        [[picture subviews] count]);
    [picture setImage:missing];
    [picture setImageFrameStyle:2];
    say("picture set: image %d style %lu\n", [picture image] != 0, [picture imageFrameStyle]);
    NSTabViewItem *item = [[NSTabViewItem alloc] init];
    [item setLabel:@"Red"];
    NSView *page = [item view];
    say("page: wants %d layer %d\n", [page wantsLayer], [page layer] != 0);
    [page setWantsLayer:1];
    say("page layered: wants %d layer %d\n", [page wantsLayer], [page layer] != 0);
    say("colours: red %d green %d blue %d yellow %d own %d\n", [[NSColor redColor] CGColor] != 0, [[NSColor greenColor] CGColor] != 0,
        [[NSColor blueColor] CGColor] != 0, [[NSColor yellowColor] CGColor] != 0, [[NSColor colorWithRed:0 green:0.5 blue:0 alpha:1] CGColor] != 0);
    [[page layer] setBackgroundColor:[[NSColor redColor] CGColor]];
    say("background: %d\n", [[page layer] backgroundColor] != 0);
    NSTabView *tabs = [[NSTabView alloc] initWithFrame:(NSRect){10, 10, 370, 250}];
    say("tabs: position %lu type %lu\n", [tabs tabPosition], [tabs tabViewType]);
    [tabs setTabPosition:2];
    say("tabs at the bottom: position %lu type %lu\n", [tabs tabPosition], [tabs tabViewType]);
    [tabs insertTabViewItem:item atIndex:0];
    NSWindow *shown = [[NSWindow alloc] initWithContentRect:(NSRect){100, 100, 390, 270} styleMask:15 backing:2 defer:0];
    [[shown contentView] addSubview:tabs];
    [[shown contentView] addSubview:picture];
    [shown setIsVisible:1];
    say("page shown: wants %d layer %d background %d\n", [page wantsLayer], [page layer] != 0, [[page layer] backgroundColor] != 0);
    walk([shown contentView], 0);
    return 0;
}
