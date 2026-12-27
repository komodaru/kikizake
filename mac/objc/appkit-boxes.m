// NSBox, NSScrollView and NSTabView as the GroupBox, Panel and TabControl examples of a Cocoa sample
// make them: what a new one holds, what the setters keep, and what accessibility reads and presses.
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
@interface NSButton : NSView
+ (instancetype)buttonWithTitle:(NSString *)title target:(id)target action:(SEL)action;
@end
@interface NSBox : NSView
- (NSString *)title;
- (void)setTitle:(NSString *)title;
- (NSView *)contentView;
- (NSUInteger)boxType;
- (NSUInteger)titlePosition;
@end
@interface NSScrollView : NSView
- (NSUInteger)borderType;
- (void)setBorderType:(NSUInteger)type;
- (BOOL)hasVerticalScroller;
- (BOOL)hasHorizontalScroller;
- (NSView *)documentView;
- (NSView *)contentView;
@end
@interface NSTabViewItem : NSObject
- (NSString *)label;
- (void)setLabel:(NSString *)label;
- (NSView *)view;
- (void)setView:(NSView *)view;
- (NSUInteger)tabState;
@end
@interface NSTabView : NSView
- (void)insertTabViewItem:(NSTabViewItem *)item atIndex:(NSInteger)index;
- (void)addTabViewItem:(NSTabViewItem *)item;
- (NSInteger)numberOfTabViewItems;
- (NSTabViewItem *)selectedTabViewItem;
- (NSInteger)indexOfTabViewItem:(NSTabViewItem *)item;
- (void)selectTabViewItemAtIndex:(NSInteger)index;
- (NSUInteger)tabViewType;
@end
@interface NSWindow : NSObject
- (instancetype)initWithContentRect:(NSRect)rect styleMask:(NSUInteger)style backing:(NSUInteger)backing defer:(BOOL)defer;
- (NSView *)contentView;
- (void)makeKeyAndOrderFront:(id)sender;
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

static NSWindow *window(void) {
    NSWindow *made = [[NSWindow alloc] initWithContentRect:(NSRect){100, 100, 640, 480} styleMask:15 backing:2 defer:0];
    [made makeKeyAndOrderFront:0];
    return made;
}

static void tabs(const char *when, NSTabView *view) {
    say("%s: items %ld selected [%s] index %ld subviews %lu\n", when, [view numberOfTabViewItems],
        [view selectedTabViewItem] == 0 ? "nil" : [[[view selectedTabViewItem] label] UTF8String],
        [view selectedTabViewItem] == 0 ? -1 : [view indexOfTabViewItem:[view selectedTabViewItem]], [[view subviews] count]);
}

int main(void) {
    [NSApplication sharedApplication];
    NSBox *box = [[NSBox alloc] initWithFrame:(NSRect){10, 10, 305, 460}];
    say("box made: title [%s] type %lu position %lu subviews %lu content %d\n", [[box title] UTF8String], [box boxType],
        [box titlePosition], [[box subviews] count], [box contentView] != 0);
    walk(box, 0);
    [box setTitle:@"GroupBox 1"];
    [box addSubview:[NSButton buttonWithTitle:@"In box" target:0 action:0]];
    say("box titled: title [%s] position %lu subviews %lu\n", [[box title] UTF8String], [box titlePosition], [[box subviews] count]);
    walk(box, 0);
    [box setTitle:@""];
    say("box untitled: title [%s] position %lu\n", [[box title] UTF8String], [box titlePosition]);
    walk(box, 0);
    NSScrollView *scroll = [[NSScrollView alloc] initWithFrame:(NSRect){10, 10, 305, 460}];
    say("scroll made: border %lu scrollers %d %d document %d subviews %lu\n", [scroll borderType], [scroll hasVerticalScroller],
        [scroll hasHorizontalScroller], [scroll documentView] != 0, [[scroll subviews] count]);
    walk(scroll, 0);
    [scroll setBorderType:1];
    say("scroll lined: border %lu\n", [scroll borderType]);
    [scroll setBorderType:3];
    say("scroll grooved: border %lu\n", [scroll borderType]);
    [scroll addSubview:[NSButton buttonWithTitle:@"In panel" target:0 action:0]];
    walk(scroll, 0);
    NSTabView *view = [[NSTabView alloc] initWithFrame:(NSRect){10, 10, 370, 250}];
    tabs("tabs made", view);
    say("type %lu\n", [view tabViewType]);
    NSTabViewItem *first = [[NSTabViewItem alloc] init];
    say("item: label [%s] view %d state %lu\n", [[first label] UTF8String], [first view] != 0, [first tabState]);
    [first setLabel:@"tabPage1"];
    NSTabViewItem *second = [[NSTabViewItem alloc] init];
    [second setLabel:@"tabPage2"];
    NSTabViewItem *third = [[NSTabViewItem alloc] init];
    [third setLabel:@"tabPage3"];
    [view insertTabViewItem:first atIndex:0];
    tabs("one", view);
    [view insertTabViewItem:second atIndex:1];
    [view insertTabViewItem:third atIndex:0];
    tabs("three", view);
    say("states %lu %lu %lu views %d %d\n", [first tabState], [second tabState], [third tabState], [first view] != 0, [second view] != 0);
    [[first view] addSubview:[NSButton buttonWithTitle:@"On page 1" target:0 action:0]];
    [[second view] addSubview:[NSButton buttonWithTitle:@"On page 2" target:0 action:0]];
    NSWindow *shown = window();
    [[shown contentView] addSubview:view];
    tabs("shown", view);
    walk(view, 0);
    NSArray *children = [view accessibilityChildren];
    for (NSUInteger at = 0; at < [children count]; at++) {
        id child = [children objectAtIndex:at];
        if (![child respondsToSelector:@selector(accessibilityRole)]) {
            [child accessibilityPerformAction:@"AXPress"];
            say("pressed child %lu\n", at);
            tabs("pressed", view);
        }
    }
    walk(view, 0);
    [view selectTabViewItemAtIndex:2];
    tabs("selected 2", view);
    walk(view, 0);
    [[shown contentView] addSubview:box];
    [[shown contentView] addSubview:scroll];
    walk([shown contentView], 0);
    return 0;
}
