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
@end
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
    return 0;
}
