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
@end
@interface NSWindow : NSObject
- (instancetype)initWithContentRect:(NSRect)rect styleMask:(NSUInteger)style backing:(NSUInteger)backing defer:(BOOL)defer;
- (NSView *)contentView;
- (void)setIsVisible:(BOOL)visible;
- (void)makeMainWindow;
- (BOOL)isKeyWindow;
- (BOOL)isMainWindow;
@end
int printf(const char *, ...);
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

@interface Target (Open)
- (void)openList:(id)timer;
@end
static NSComboBox *opened;
@implementation Target (Open)
- (void)openList:(id)timer {
    say("list open: expanded %d\n", [opened isAccessibilityExpanded]);
    NSArray *children = [opened accessibilityChildren];
    for (NSUInteger at = 0; at < [children count]; at++) {
        walk([children objectAtIndex:at], 1);
    }
    for (NSUInteger at = 0; at < [children count]; at++) {
        id child = [children objectAtIndex:at];
        if (![child respondsToSelector:@selector(accessibilityRole)]) {
            continue;
        }
        NSArray *rows = [child accessibilityChildren];
        for (NSUInteger down = 0; down < [rows count]; down++) {
            id row = [rows objectAtIndex:down];
            if (![row respondsToSelector:@selector(accessibilityRole)]) {
                continue;
            }
            NSArray *cells = [row accessibilityChildren];
            id chosen = [cells count] > 2 ? [cells objectAtIndex:2] : 0;
            if (chosen != 0) {
                say("press row 2: %d\n", [chosen accessibilityPerformPress]);
                return;
            }
        }
        if ([rows count] > 2) {
            say("press item 2: %d\n", [[rows objectAtIndex:2] accessibilityPerformPress]);
            return;
        }
    }
}
@end
static void show(const char *when, NSComboBox *combo) {
    say("%s: index %ld items %ld value [%s] object [%s] editable %d selectable %d fired %d\n", when, [combo indexOfSelectedItem],
        [combo numberOfItems], [[combo stringValue] UTF8String], text([combo objectValueOfSelectedItem]), [combo isEditable],
        [combo isSelectable], fired);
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
    [[NSRunLoop currentRunLoop] addTimer:[NSTimer timerWithTimeInterval:1.0 target:target selector:@selector(openList:) userInfo:0 repeats:0]
                                 forMode:NSRunLoopCommonModes];
    say("open by the button\n");
    [[[[[combo accessibilityChildren] objectAtIndex:0] accessibilityChildren] objectAtIndex:0] accessibilityPerformAction:@"AXPress"];
    show("pressed", combo);
    [[NSRunLoop currentRunLoop] runUntilDate:[NSDate dateWithTimeIntervalSinceNow:3.0]];
    show("after the list", combo);
    return 0;
}
