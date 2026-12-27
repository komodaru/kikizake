// NSComboBox as the ComboBox example of a Cocoa sample uses it: what selecting does, when the action is
// sent, what typing a text does to the selection, and what accessibility reads and presses.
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
+ (Class)class;
- (BOOL)isKindOfClass:(Class)other;
- (NSString *)description;
- (NSString *)className;
- (NSString *)accessibilityRole;
- (NSString *)accessibilitySubrole;
- (NSString *)accessibilityTitle;
- (id)accessibilityValue;
- (NSString *)accessibilityLabel;
- (id)accessibilityChildren;
- (BOOL)accessibilityPerformPress;
- (void)setAccessibilitySelected:(BOOL)selected;
- (BOOL)respondsToSelector:(SEL)selector;
- (id)accessibilityAttributeValue:(NSString *)attribute;
- (void)accessibilityPerformAction:(NSString *)action;
- (id)accessibilityActionNames;
- (NSString *)accessibilityRoleDescription;
@end
@interface NSString : NSObject
- (const char *)UTF8String;
- (BOOL)isEqualToString:(NSString *)other;
@end
@interface NSArray : NSObject
- (NSUInteger)count;
- (id)objectAtIndex:(NSUInteger)index;
@end
@interface NSView : NSObject
- (instancetype)initWithFrame:(NSRect)frame;
- (void)addSubview:(NSView *)view;
- (NSArray *)subviews;
- (NSRect)convertRect:(NSRect)rect toView:(NSView *)view;
- (id)window;
@end
@interface NSWindow : NSObject
- (instancetype)initWithContentRect:(NSRect)rect styleMask:(NSUInteger)style backing:(NSUInteger)backing defer:(BOOL)defer;
- (NSView *)contentView;
- (void)setIsVisible:(BOOL)visible;
- (void)makeMainWindow;
- (NSInteger)windowNumber;
- (NSRect)frame;
- (BOOL)isVisible;
- (BOOL)isKeyWindow;
- (BOOL)isMainWindow;
@end
int printf(const char *, ...);
void exit(int);
int fflush(void *);
#define say(...) (printf(__VA_ARGS__), fflush(0))
static const char *text(id value) {
    return value == 0 ? "nil" : [[value description] UTF8String];
}
@interface NSApplication : NSObject
+ (NSApplication *)sharedApplication;
- (BOOL)setActivationPolicy:(NSInteger)policy;
- (void)activateIgnoringOtherApps:(BOOL)flag;
- (NSArray *)windows;
- (void)postEvent:(id)event atStart:(BOOL)start;
- (void)stop:(id)sender;
@end
typedef struct __CFRunLoop *CFRunLoopRef;
@interface NSTimer : NSObject
+ (NSTimer *)timerWithTimeInterval:(double)interval target:(id)target selector:(SEL)selector userInfo:(id)info repeats:(BOOL)repeats;
@end
@interface NSDate : NSObject
+ (NSDate *)dateWithTimeIntervalSinceNow:(double)seconds;
@end
@interface NSRunLoop : NSObject
+ (NSRunLoop *)currentRunLoop;
- (void)addTimer:(NSTimer *)timer forMode:(NSString *)mode;
- (void)runUntilDate:(NSDate *)date;
@end
extern NSString *const NSRunLoopCommonModes;
@interface NSComboBox : NSView
- (void)addItemWithObjectValue:(id)value;
- (void)setTarget:(id)target;
- (void)setAction:(SEL)action;
- (void)selectItemAtIndex:(NSInteger)index;
- (NSInteger)indexOfSelectedItem;
- (NSInteger)numberOfItems;
- (NSString *)stringValue;
- (void)setStringValue:(NSString *)value;
- (id)objectValueOfSelectedItem;
- (BOOL)isEditable;
- (void)setEditable:(BOOL)editable;
- (BOOL)isSelectable;
- (void)performClick:(id)sender;
- (BOOL)isAccessibilityExpanded;
- (void)setAccessibilityValue:(id)value;
@end
static int fired;
@interface Target : NSObject
@end
@implementation Target
- (void)changed:(id)sender {
    fired++;
}
@end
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
           text([element accessibilityValue]), text([element accessibilityLabel]));
    NSArray *children = [element accessibilityChildren];
    for (NSUInteger at = 0; depth < 4 && at < [children count]; at++) {
        walk([children objectAtIndex:at], depth + 1);
    }
}

static void show(const char *when, NSComboBox *combo) {
    say("%s: index %ld items %ld value [%s] object [%s] editable %d selectable %d fired %d\n", when, [combo indexOfSelectedItem],
        [combo numberOfItems], [[combo stringValue] UTF8String], text([combo objectValueOfSelectedItem]), [combo isEditable],
        [combo isSelectable], fired);
}

static NSComboBox *opened;
typedef struct {
    double x, y;
} Point;
@interface NSEvent : NSObject
+ (NSEvent *)keyEventWithType:(NSUInteger)type location:(NSPoint)location modifierFlags:(NSUInteger)flags timestamp:(double)time windowNumber:(NSInteger)window context:(id)context characters:(NSString *)characters charactersIgnoringModifiers:(NSString *)plain isARepeat:(BOOL)repeated keyCode:(unsigned short)code;
+ (NSEvent *)mouseEventWithType:(NSUInteger)type location:(NSPoint)location modifierFlags:(NSUInteger)flags timestamp:(double)time windowNumber:(NSInteger)window context:(id)context eventNumber:(NSInteger)number clickCount:(NSInteger)clicks pressure:(float)pressure;
@end
typedef struct {
    double width, height;
} NSSize;
@interface NSValue : NSObject
- (NSPoint)pointValue;
- (NSSize)sizeValue;
@end
@interface NSScreen : NSObject
+ (NSScreen *)mainScreen;
- (NSRect)frame;
@end
static void key(NSApplication *app, NSInteger window, NSString *characters, unsigned short code) {
    for (NSUInteger type = 10; type <= 11; type++) {
        [app postEvent:[NSEvent keyEventWithType:type location:(NSPoint){0, 0} modifierFlags:0 timestamp:0 windowNumber:window context:0 characters:characters charactersIgnoringModifiers:characters isARepeat:0 keyCode:code]
               atStart:0];
    }
}
static void mouse(NSApplication *app, NSInteger window, NSUInteger type, NSPoint at) {
    [app postEvent:[NSEvent mouseEventWithType:type location:at modifierFlags:0 timestamp:0 windowNumber:window context:0 eventNumber:0 clickCount:1 pressure:1]
           atStart:0];
}
@interface NSTableView : NSView
- (NSRect)rectOfRow:(NSInteger)row;
- (NSInteger)numberOfRows;
@end
static NSTableView *table_in(NSView *view) {
    if ([view isKindOfClass:[NSTableView class]]) {
        return (NSTableView *)view;
    }
    NSArray *below = [view subviews];
    for (NSUInteger at = 0; at < [below count]; at++) {
        NSTableView *inside = table_in([below objectAtIndex:at]);
        if (inside != 0) {
            return inside;
        }
    }
    return 0;
}
static id found(id element, NSString *role) {
    if (![element respondsToSelector:@selector(accessibilityRole)]) {
        return 0;
    }
    if ([[element accessibilityRole] isEqualToString:role]) {
        return element;
    }
    NSArray *children = [element accessibilityChildren];
    for (NSUInteger at = 0; at < [children count]; at++) {
        id inside = found([children objectAtIndex:at], role);
        if (inside != 0) {
            return inside;
        }
    }
    return 0;
}
static void later(double seconds, id target, SEL selector);
@interface Target (Open)
- (void)choose:(id)timer;
- (void)report:(id)timer;
- (void)open:(id)timer;
- (void)click:(id)timer;
- (void)clicked:(id)timer;
@end
@implementation Target (Open)
- (void)choose:(id)timer {
    id list = found([[opened accessibilityChildren] objectAtIndex:0], @"AXList");
    say("list open: expanded %d list %d\n", [opened isAccessibilityExpanded], list != 0);
    NSApplication *app = [NSApplication sharedApplication];
    NSInteger window = [[[app windows] objectAtIndex:0] windowNumber];
    say("post down, down, return\n");
    key(app, window, @"\uF701", 125);
    key(app, window, @"\uF701", 125);
    key(app, window, @"\r", 36);
    show("after press", opened);
}
- (void)report:(id)timer {
    show("later", opened);
    say("list left: %d\n", found([[opened accessibilityChildren] objectAtIndex:0], @"AXList") != 0);
    [opened selectItemAtIndex:0];
    fired = 0;
    say("open again, then click item 2\n");
    later(1.0, self, @selector(open:));
    later(3.0, self, @selector(click:));
    later(5.0, self, @selector(clicked:));
}
- (void)open:(id)timer {
    [found([[opened accessibilityChildren] objectAtIndex:0], @"AXButton") accessibilityPerformAction:@"AXPress"];
}
- (void)click:(id)timer {
    NSApplication *app = [NSApplication sharedApplication];
    NSArray *windows = [app windows];
    for (NSUInteger index = 0; index < [windows count]; index++) {
        NSTableView *table = table_in([[windows objectAtIndex:index] contentView]);
        if (table != 0 && [[windows objectAtIndex:index] isVisible]) {
            NSRect row = [table convertRect:[table rectOfRow:1] toView:0];
            NSPoint inside = {row.x + row.width / 2, row.y + row.height / 2};
            say("click row 1 of %ld\n", [table numberOfRows]);
            mouse(app, [[table window] windowNumber], 1, inside);
            mouse(app, [[table window] windowNumber], 2, inside);
            return;
        }
    }
    say("no list is showing\n");
}
- (void)clicked:(id)timer {
    show("clicked", opened);
    say("list left: %d\n", found([[opened accessibilityChildren] objectAtIndex:0], @"AXList") != 0);
    exit(0);
}
@end
static void later(double seconds, id target, SEL selector) {
    [[NSRunLoop currentRunLoop] addTimer:[NSTimer timerWithTimeInterval:seconds target:target selector:selector userInfo:0 repeats:0]
                                 forMode:NSRunLoopCommonModes];
}

int main(void) {
    [NSApplication sharedApplication];
    Target *target = [[Target alloc] init];
    NSComboBox *combo = [[NSComboBox alloc] initWithFrame:(NSRect){10, 260, 121, 26}];
    show("made", combo);
    [combo addItemWithObjectValue:@"item1"];
    [combo addItemWithObjectValue:@"item2"];
    [combo addItemWithObjectValue:@"item3"];
    [combo setTarget:target];
    [combo setAction:@selector(changed:)];
    show("filled", combo);
    [combo selectItemAtIndex:1];
    show("selected 1", combo);
    [combo setStringValue:@"item3"];
    show("typed an item", combo);
    [combo setStringValue:@"other"];
    show("typed other", combo);
    [combo selectItemAtIndex:0];
    [combo setEditable:0];
    show("not editable", combo);
    NSWindow *shown = [[NSWindow alloc] initWithContentRect:(NSRect){100, 100, 300, 300} styleMask:15 backing:2 defer:0];
    [[shown contentView] addSubview:combo];
    [shown setIsVisible:1];
    walk([shown contentView], 0);
    [combo setEditable:1];
    walk([shown contentView], 0);
    say("value set by accessibility\n");
    [combo setAccessibilityValue:@"item2"];
    show("accessibility value", combo);
    say("expanded %d\n", [combo isAccessibilityExpanded]);
    NSArray *children = [combo accessibilityChildren];
    say("children %lu\n", [children count]);
    for (NSUInteger at = 0; at < [children count]; at++) {
        walk([children objectAtIndex:at], 1);
    }
    NSApplication *app = [NSApplication sharedApplication];
    say("policy %d\n", [app setActivationPolicy:0]);
    [app activateIgnoringOtherApps:1];
    [combo selectItemAtIndex:0];
    fired = 0;
    opened = combo;
    later(1.0, target, @selector(choose:));
    later(3.0, target, @selector(report:));
    say("open by the button\n");
    [[[[[combo accessibilityChildren] objectAtIndex:0] accessibilityChildren] objectAtIndex:0] accessibilityPerformAction:@"AXPress"];
    show("pressed", combo);
    [[NSRunLoop currentRunLoop] runUntilDate:[NSDate dateWithTimeIntervalSinceNow:12.0]];
    show("after the list", combo);
    return 0;
}
