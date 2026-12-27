// NSMenu as the MainMenu example of a Cocoa sample builds the menu bar: what new menus and items hold,
// which items are enabled when their actions are the window's, and what performing one sends.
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
@interface NSMenu : NSObject
- (instancetype)initWithTitle:(NSString *)title;
- (NSString *)title;
- (void)addItem:(id)item;
- (NSArray *)itemArray;
- (BOOL)autoenablesItems;
- (void)update;
- (void)performActionForItemAtIndex:(NSInteger)index;
@end
@interface NSMenuItem : NSObject
- (instancetype)initWithTitle:(NSString *)title action:(SEL)action keyEquivalent:(NSString *)key;
+ (NSMenuItem *)separatorItem;
- (NSString *)title;
- (NSString *)keyEquivalent;
- (NSUInteger)keyEquivalentModifierMask;
- (void)setSubmenu:(NSMenu *)menu;
- (NSMenu *)submenu;
- (BOOL)isEnabled;
- (BOOL)isSeparatorItem;
- (BOOL)isHidden;
@end
@interface NSApplication : NSObject
+ (NSApplication *)sharedApplication;
- (void)setMainMenu:(NSMenu *)menu;
- (NSMenu *)mainMenu;
- (void)setWindowsMenu:(NSMenu *)menu;
- (void)setHelpMenu:(NSMenu *)menu;
- (void)setServicesMenu:(NSMenu *)menu;
- (id)targetForAction:(SEL)action;
- (BOOL)setActivationPolicy:(NSInteger)policy;
- (void)activateIgnoringOtherApps:(BOOL)flag;
- (void)finishLaunching;
@end
@interface NSProcessInfo : NSObject
+ (NSProcessInfo *)processInfo;
- (NSString *)processName;
@end
void NSLog(NSString *format, ...);
@interface NSDate : NSObject
+ (NSDate *)dateWithTimeIntervalSinceNow:(double)seconds;
@end
@interface NSRunLoop : NSObject
+ (NSRunLoop *)currentRunLoop;
- (void)runUntilDate:(NSDate *)date;
@end
@interface NSWindow (Order)
- (void)makeKeyAndOrderFront:(id)sender;
@end
@interface Window : NSWindow
@end
@implementation Window
- (void)fileNew:(id)sender {
    say("fileNew from [%s]\n", [[sender title] UTF8String]);
    NSLog(@"MainMenu/File/New");
}
@end

static void list(NSMenu *menu, int depth) {
    NSArray *items = [menu itemArray];
    for (NSUInteger at = 0; at < [items count]; at++) {
        NSMenuItem *item = [items objectAtIndex:at];
        say("%*s[%s] key [%s] mask %lx enabled %d separator %d hidden %d\n", depth * 2, "", [[item title] UTF8String],
            [[item keyEquivalent] UTF8String], [item keyEquivalentModifierMask], [item isEnabled], [item isSeparatorItem], [item isHidden]);
        if ([item submenu] != 0) {
            say("%*s menu [%s] autoenables %d\n", depth * 2, "", [[[item submenu] title] UTF8String], [[item submenu] autoenablesItems]);
            list([item submenu], depth + 1);
        }
    }
}

static NSMenu *submenu(NSMenu *bar, NSString *title) {
    NSMenuItem *holder = [[NSMenuItem alloc] init];
    NSMenu *menu = [[NSMenu alloc] initWithTitle:title];
    [bar addItem:holder];
    [holder setSubmenu:menu];
    return menu;
}

int main(void) {
    NSApplication *app = [NSApplication sharedApplication];
    say("process [%s] menu %d\n", [[[NSProcessInfo processInfo] processName] UTF8String], [app mainMenu] != 0);
    NSMenu *bar = [[NSMenu alloc] init];
    say("bar title [%s] autoenables %d\n", [[bar title] UTF8String], [bar autoenablesItems]);
    NSMenuItem *empty = [[NSMenuItem alloc] init];
    say("empty item: title [%s] key [%s] mask %lx enabled %d\n", [[empty title] UTF8String], [[empty keyEquivalent] UTF8String],
        [empty keyEquivalentModifierMask], [empty isEnabled]);
    [app setMainMenu:bar];
    NSMenu *first = submenu(bar, @"First");
    [first addItem:[[NSMenuItem alloc] initWithTitle:@"About" action:@selector(orderFrontStandardAboutPanel:) keyEquivalent:@""]];
    [first addItem:[NSMenuItem separatorItem]];
    [first addItem:[[NSMenuItem alloc] initWithTitle:@"Quit" action:@selector(terminate:) keyEquivalent:@"q"]];
    NSMenu *file = submenu(bar, @"File");
    [file addItem:[[NSMenuItem alloc] initWithTitle:@"New" action:@selector(fileNew:) keyEquivalent:@"n"]];
    [file addItem:[[NSMenuItem alloc] initWithTitle:@"Open" action:@selector(fileOpen:) keyEquivalent:@"o"]];
    [file addItem:[[NSMenuItem alloc] initWithTitle:@"Redo" action:@selector(fileNew:) keyEquivalent:@"Z"]];
    [file addItem:[[NSMenuItem alloc] initWithTitle:@"None" action:0 keyEquivalent:@""]];
    submenu(bar, @"Window");
    list(bar, 0);
    Window *window = [[Window alloc] initWithContentRect:(NSRect){100, 100, 300, 300} styleMask:15 backing:2 defer:0];
    [window setIsVisible:1];
    [window makeMainWindow];
    say("key %d main %d new target %d\n", [window isKeyWindow], [window isMainWindow], [app targetForAction:@selector(fileNew:)] != 0);
    [file update];
    [first update];
    [app setWindowsMenu:file];
    list(bar, 0);
    say("perform New\n");
    [file performActionForItemAtIndex:0];
    say("perform Open\n");
    [file performActionForItemAtIndex:1];
    say("policy %d\n", [app setActivationPolicy:0]);
    [app finishLaunching];
    [app activateIgnoringOtherApps:1];
    [window makeKeyAndOrderFront:0];
    [[NSRunLoop currentRunLoop] runUntilDate:[NSDate dateWithTimeIntervalSinceNow:1.0]];
    say("key %d main %d new target %d\n", [window isKeyWindow], [window isMainWindow], [app targetForAction:@selector(fileNew:)] != 0);
    [file update];
    list(bar, 0);
    say("perform New\n");
    [file performActionForItemAtIndex:0];
    say("perform Open\n");
    [file performActionForItemAtIndex:1];
    say("end\n");
    return 0;
}
