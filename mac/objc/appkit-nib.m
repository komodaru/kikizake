// A nib compiled from appkit-nib.xib, loaded with a file's owner of our own class: what objects it
// makes, in what order the owner hears of them, and what they hold. Declares what it uses.
typedef long NSInteger;
typedef unsigned long NSUInteger;
typedef signed char BOOL;
typedef struct { double x, y, width, height; } NSRect;
__attribute__((objc_root_class))
@interface NSObject {
    Class isa;
}
+ (instancetype)alloc;
- (instancetype)init;
- (id)performSelector:(SEL)selector withObject:(id)object;
@end
@interface NSString : NSObject
+ (instancetype)stringWithUTF8String:(const char *)text;
- (const char *)UTF8String;
@end
@interface NSArray : NSObject
- (NSUInteger)count;
- (id)objectAtIndex:(NSUInteger)index;
@end
@interface NSData : NSObject
+ (instancetype)dataWithContentsOfFile:(NSString *)path;
@end
@interface NSNib : NSObject
- (instancetype)initWithNibData:(NSData *)data bundle:(id)bundle;
- (BOOL)instantiateWithOwner:(id)owner topLevelObjects:(NSArray **)objects;
@end
@interface NSApplication : NSObject
+ (NSApplication *)sharedApplication;
- (BOOL)setActivationPolicy:(NSInteger)policy;
- (id)mainMenu;
@end
@interface NSView : NSObject
- (NSArray *)subviews;
- (NSRect)frame;
@end
@interface NSWindow : NSObject
- (NSString *)title;
- (NSView *)contentView;
- (NSRect)frame;
- (NSUInteger)styleMask;
- (BOOL)isVisible;
- (BOOL)isReleasedWhenClosed;
- (id)firstResponder;
@end
@interface NSControl : NSView
- (NSString *)stringValue;
- (NSString *)title;
- (NSInteger)state;
- (id)target;
- (SEL)action;
- (BOOL)isEditable;
- (BOOL)isSelectable;
- (BOOL)isBordered;
- (BOOL)isBezeled;
- (void)performClick:(id)sender;
- (id)cell;
- (BOOL)drawsBackground;
@end
@interface NSImage : NSObject
- (NSString *)name;
@end
@interface NSButtonCell : NSObject
- (NSUInteger)showsStateBy;
- (NSUInteger)highlightsBy;
- (NSUInteger)imagePosition;
- (NSUInteger)bezelStyle;
- (NSImage *)image;
- (NSImage *)alternateImage;
@end
@interface NSMenuItem : NSObject
- (NSString *)title;
- (NSString *)keyEquivalent;
- (NSUInteger)keyEquivalentModifierMask;
- (id)target;
- (SEL)action;
- (id)submenu;
@end
@interface NSMenu : NSObject
- (NSString *)title;
- (NSArray *)itemArray;
@end

int printf(const char *, ...);
const char *object_getClassName(id);
const char *sel_getName(SEL);
int strcmp(const char *, const char *);

@interface Owner : NSObject {
    NSWindow *window;
    NSControl *field;
}
@end

@implementation Owner
- (void)setWindow:(NSWindow *)value {
    printf("setWindow: %s\n", object_getClassName(value));
    window = value;
}
- (void)setField:(NSControl *)value {
    printf("setField: %s \"%s\"\n", object_getClassName(value), [[value stringValue] UTF8String]);
    field = value;
}
- (void)awakeFromNib {
    printf("awakeFromNib window=%d field=%d visible=%d\n", window != 0, field != 0, [window isVisible]);
}
- (void)press:(id)sender {
    printf("press: from %s\n", object_getClassName(sender));
}
- (NSWindow *)window {
    return window;
}
@end

static void rect(const char *what, NSRect r) {
    printf("%s %g %g %g %g\n", what, r.x, r.y, r.width, r.height);
}

static void menu(NSMenu *shown, int depth) {
    printf("%*smenu \"%s\"\n", depth, "", [[shown title] UTF8String]);
    NSArray *items = [shown itemArray];
    for (NSUInteger i = 0; i < [items count]; i++) {
        NSMenuItem *item = [items objectAtIndex:i];
        printf("%*sitem \"%s\" key \"%s\" mask %lu action %s target %d\n", depth, "", [[item title] UTF8String],
            [[item keyEquivalent] UTF8String], [item keyEquivalentModifierMask],
            [item action] ? sel_getName([item action]) : "-", [item target] != 0);
        if ([item submenu])
            menu([item submenu], depth + 2);
    }
}

int main(int argc, char **argv) {
    @autoreleasepool {
        NSApplication *app = [NSApplication sharedApplication];
        [app setActivationPolicy:0];
        NSData *data = [NSData dataWithContentsOfFile:[NSString stringWithUTF8String:argv[1]]];
        NSNib *nib = [[NSNib alloc] initWithNibData:data bundle:0];
        Owner *owner = [[Owner alloc] init];
        NSArray *top = 0;
        BOOL made = [nib instantiateWithOwner:owner topLevelObjects:&top];
        printf("made %d objects %lu\n", made, [top count]);
        // (the order of the top objects differs between two runs, so their classes are sorted)
        const char *names[16];
        NSUInteger count = [top count] < 16 ? [top count] : 16;
        for (NSUInteger i = 0; i < count; i++) {
            const char *name = object_getClassName([top objectAtIndex:i]);
            NSUInteger at = i;
            for (; at > 0 && strcmp(names[at - 1], name) > 0; at--)
                names[at] = names[at - 1];
            names[at] = name;
        }
        for (NSUInteger i = 0; i < count; i++)
            printf("top %s\n", names[i]);
        NSWindow *window = [owner window];
        printf("title \"%s\" style %lu visible %d releasedWhenClosed %d firstResponder %s\n", [[window title] UTF8String],
            [window styleMask], [window isVisible], [window isReleasedWhenClosed], object_getClassName([window firstResponder]));
        rect("window", [window frame]);
        NSArray *views = [[window contentView] subviews];
        printf("content %s subviews %lu\n", object_getClassName([window contentView]), [views count]);
        for (NSUInteger i = 0; i < [views count]; i++) {
            NSControl *view = [views objectAtIndex:i];
            printf("view %s", object_getClassName(view));
            rect("", [view frame]);
            printf("  value \"%s\" action %s target %d\n", [[view stringValue] UTF8String],
                [view action] ? sel_getName([view action]) : "-", [view target] != 0);
        }
        NSControl *ok = [views objectAtIndex:0];
        NSControl *text = [views objectAtIndex:1];
        NSControl *check = [views objectAtIndex:3];
        printf("button title \"%s\" state %ld\n", [[ok title] UTF8String], [ok state]);
        printf("field editable %d selectable %d bordered %d bezeled %d\n", [text isEditable], [text isSelectable],
            [text isBordered], [text isBezeled]);
        printf("check title \"%s\" state %ld\n", [[check title] UTF8String], [check state]);
        printf("field drawsBackground %d\n", [text drawsBackground]);
        NSControl *buttons[] = {ok, check};
        for (int i = 0; i < 2; i++) {
            NSButtonCell *cell = [buttons[i] cell];
            printf("cell shows %lu highlights %lu position %lu bezel %lu image %s alternate %s\n", [cell showsStateBy],
                [cell highlightsBy], [cell imagePosition], [cell bezelStyle],
                [cell image] ? ([[cell image] name] ? [[[cell image] name] UTF8String] : "(unnamed)") : "-",
                [cell alternateImage] ? ([[cell alternateImage] name] ? [[[cell alternateImage] name] UTF8String] : "(unnamed)") : "-");
        }
        [ok performClick:0];
        printf("main menu set %d\n", [app mainMenu] != 0);
        if ([app mainMenu])
            menu([app mainMenu], 0);
    }
    return 0;
}
