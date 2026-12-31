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
@interface NSArray : NSObject
- (unsigned long)count;
- (id)objectAtIndex:(unsigned long)index;
@end
@interface NSView : NSObject
- (NSArray *)subviews;
- (signed char)isHidden;
- (NSString *)className;
- (signed char)respondsToSelector:(SEL)selector;
- (id)performSelector:(SEL)selector;
@end
@interface NSIndexSet : NSObject
+ (NSIndexSet *)indexSetWithIndex:(unsigned long)index;
@end
@interface NSTableView : NSView
- (SEL)action;
- (id)target;
- (signed char)sendAction:(SEL)action to:(id)target;
- (id)delegate;
- (long)numberOfRows;
- (long)selectedRow;
- (id)viewAtColumn:(long)column row:(long)row makeIfNecessary:(signed char)make;
- (void)selectRowIndexes:(NSIndexSet *)indexes byExtendingSelection:(signed char)extend;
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
- (NSView *)contentView;
@end
@interface NSTextField : NSObject
- (instancetype)initWithFrame:(NSRect)frame;
- (NSFont *)font;
- (void)setFont:(NSFont *)font;
- (NSColor *)textColor;
@end
@interface NSFontPanel : NSWindow
- (void)setPanelFont:(NSFont *)font isMultiple:(signed char)flag;
- (NSFont *)panelConvertFont:(NSFont *)font;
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
- (void)setTarget:(id)target;
- (void)modifyFontViaPanel:(id)sender;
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
    NSFont *start = [(NSFontManager *)sender selectedFont];
    if (start)
        font("converted inside", [(NSFontManager *)sender convertFont:start]);
    font("converted other", [(NSFontManager *)sender convertFont:[NSFont fontWithName:(NSString *)@"Times-BoldItalic" size:20]]);
}
@end

static void turn(void) {
    [[NSRunLoop currentRunLoop] runUntilDate:[NSDate dateWithTimeIntervalSinceNow:0.5]];
}

static void dump(NSView *view, int depth) {
    NSArray *children = [view subviews];
    for (unsigned long i = 0; i < [children count] && depth < 14; i++) {
        NSView *child = [children objectAtIndex:i];
        say("%*s%s", depth * 2 + 2, "", [[child className] UTF8String]);
        if ([child respondsToSelector:@selector(title)])
            say(" title %s", text([child performSelector:@selector(title)]));
        else if ([child respondsToSelector:@selector(stringValue)])
            say(" string %s", text([child performSelector:@selector(stringValue)]));
        if ([child isHidden])
            say(" hidden");
        say("\n");
        dump(child, depth + 1);
    }
}

static int same(const char *a, const char *b) {
    while (*a && *a == *b) { a++; b++; }
    return *a == *b;
}
static int ends(const char *name, const char *tail) {
    int n = 0, t = 0;
    while (name[n]) n++;
    while (tail[t]) t++;
    return n >= t && same(name + n - t, tail);
}
static NSTableView *lists[2];
static void find(NSView *view) {
    NSArray *children = [view subviews];
    for (unsigned long i = 0; i < [children count]; i++) {
        NSView *child = [children objectAtIndex:i];
        const char *name = [[child className] UTF8String];
        if (ends(name, "FontPanelTableView")) lists[0] = (NSTableView *)child;
        if (ends(name, "FontPanelOutlineView")) lists[1] = (NSTableView *)child;
        find(child);
    }
}
static void words(NSView *view) {
    if ([view respondsToSelector:@selector(stringValue)])
        say(" [%s]", text([view performSelector:@selector(stringValue)]));
    NSArray *children = [view subviews];
    for (unsigned long i = 0; i < [children count]; i++)
        words([children objectAtIndex:i]);
}
static long rows(const char *what, NSTableView *list, const char *wanted) {
    long found = -1, count = [list numberOfRows];
    say("%s rows %ld selected %ld:", what, count, [list selectedRow]);
    for (long row = 0; row < count && row < 12; row++) {
        NSView *cell = [list viewAtColumn:0 row:row makeIfNecessary:1];
        say(" %ld", row);
        words(cell);
    }
    say("\n");
    for (long row = 0; row < count; row++) {
        NSView *cell = [list viewAtColumn:0 row:row makeIfNecessary:1];
        NSArray *children = [cell subviews];
        for (unsigned long i = 0; i < [children count]; i++) {
            NSView *child = [children objectAtIndex:i];
            if ([child respondsToSelector:@selector(stringValue)] && wanted && same(text([child performSelector:@selector(stringValue)]), wanted))
                found = row;
        }
    }
    return found;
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
    say("contents\n");
    dump([panel contentView], 0);
    find([panel contentView]);
    [manager setTarget:window];
    long arial = rows("families", lists[1], "Arial");
    rows("table", lists[0], 0);
    say("arial row %ld\n", arial);
    if (arial >= 0) {
        [lists[1] selectRowIndexes:[NSIndexSet indexSetWithIndex:arial] byExtendingSelection:0];
        turn();
        say("picked family\n");
        font("selected", [manager selectedFont]);
        font("converted", [manager convertFont:[label font]]);
        rows("table", lists[0], 0);
        rows("families", lists[1], 0);
        SEL action = [lists[1] action];
        say("family action %s target %s delegate %s\n", action ? sel_getName(action) : "nil",
            [lists[1] target] ? [[[lists[1] target] className] UTF8String] : "nil",
            [lists[1] delegate] ? [[[lists[1] delegate] className] UTF8String] : "nil");
        say("sent %d\n", action ? [lists[1] sendAction:action to:[lists[1] target]] : 0);
        turn();
        font("converted", [manager convertFont:[label font]]);
        rows("table", lists[0], 0);
    }
    font("after family", [manager selectedFont]);
    long courier = rows("families", lists[1], "Courier New");
    say("courier row %ld\n", courier);
    [lists[1] selectRowIndexes:[NSIndexSet indexSetWithIndex:courier] byExtendingSelection:0];
    [lists[1] sendAction:[lists[1] action] to:[lists[1] target]];
    turn();
    font("after courier", [manager selectedFont]);
    say("face\n");
    [lists[0] selectRowIndexes:[NSIndexSet indexSetWithIndex:2] byExtendingSelection:0];
    say("face action %s\n", [lists[0] action] ? sel_getName([lists[0] action]) : "nil");
    if ([lists[0] action])
        [lists[0] sendAction:[lists[0] action] to:[lists[0] target]];
    turn();
    font("after face", [manager selectedFont]);
    static const char *const wanted[] = {"Arial", "Courier", "Helvetica", "Menlo", "Times New Roman"};
    for (int i = 0; i < 5; i++) {
        long row = rows("families", lists[1], wanted[i]);
        say("family %s row %ld\n", wanted[i], row);
        if (row < 0) continue;
        [manager setSelectedFont:[label font] isMultiple:0];
        [lists[1] selectRowIndexes:[NSIndexSet indexSetWithIndex:row] byExtendingSelection:0];
        [lists[1] sendAction:[lists[1] action] to:[lists[1] target]];
        turn();
        font("picked", [manager selectedFont]);
        rows("faces", lists[0], 0);
        for (long face = 0; face < [lists[0] numberOfRows]; face++) {
            [lists[0] selectRowIndexes:[NSIndexSet indexSetWithIndex:face] byExtendingSelection:0];
            [lists[0] sendAction:[lists[0] action] to:[lists[0] target]];
            turn();
            say("face %ld ", face);
            font("is", [manager selectedFont]);
        }
    }
    say("bold then another family\n");
    long arial2 = rows("families", lists[1], "Arial");
    [lists[1] selectRowIndexes:[NSIndexSet indexSetWithIndex:arial2] byExtendingSelection:0];
    [lists[1] sendAction:[lists[1] action] to:[lists[1] target]];
    turn();
    [lists[0] selectRowIndexes:[NSIndexSet indexSetWithIndex:2] byExtendingSelection:0];
    [lists[0] sendAction:[lists[0] action] to:[lists[0] target]];
    turn();
    long menlo = rows("families", lists[1], "Menlo");
    [lists[1] selectRowIndexes:[NSIndexSet indexSetWithIndex:menlo] byExtendingSelection:0];
    [lists[1] sendAction:[lists[1] action] to:[lists[1] target]];
    turn();
    font("then", [manager selectedFont]);
    rows("faces", lists[0], 0);
    say("set a listed font\n");
    [manager setSelectedFont:[NSFont fontWithName:(NSString *)@"Arial-ItalicMT" size:18] isMultiple:0];
    turn();
    say("family row %ld face row %ld\n", [lists[1] selectedRow], [lists[0] selectedRow]);
    rows("faces", lists[0], 0);
    long menlo2 = rows("families", lists[1], "Menlo");
    [lists[1] selectRowIndexes:[NSIndexSet indexSetWithIndex:menlo2] byExtendingSelection:0];
    [lists[1] sendAction:[lists[1] action] to:[lists[1] target]];
    turn();
    font("then", [manager selectedFont]);
    [label setFont:[NSFont fontWithName:(NSString *)@"Helvetica" size:18]];
    font("set", [label font]);
    return 0;
}
