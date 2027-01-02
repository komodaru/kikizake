// -[NSMenuItem tag], -[NSMenu itemWithTag:] and -[NSMenu indexOfItemWithTag:]: the default tag, which of two
// items with one tag is found, and whether submenus are searched. Declares what it uses; needs no SDK header.
typedef unsigned long NSUInteger;
typedef long NSInteger;

__attribute__((objc_root_class))
@interface NSObject {
    Class isa;
}
+ (instancetype)alloc;
- (instancetype)init;
- (void)release;
- (void)dealloc;
- (id)performSelector:(SEL)selector;
- (id)performSelector:(SEL)selector withObject:(id)one;
- (id)performSelector:(SEL)selector withObject:(id)one withObject:(id)two;
+ (id)performSelector:(SEL)selector withObject:(id)one;
@end
@interface NSAutoreleasePool : NSObject
@end
@interface NSMenuItem : NSObject
+ (instancetype)separatorItem;
- (instancetype)initWithTitle:(id)title action:(SEL)action keyEquivalent:(id)key;
- (NSInteger)tag;
- (void)setTag:(NSInteger)tag;
- (void)setSubmenu:(id)menu;
@end
@interface NSMenu : NSObject
- (instancetype)initWithTitle:(id)title;
- (void)addItem:(NSMenuItem *)item;
- (NSMenuItem *)itemWithTag:(NSInteger)tag;
- (id)title;
// (a private method some applications send to mark their application menu)
- (void)_setMenuName:(id)name;
- (NSInteger)indexOfItemWithTag:(NSInteger)tag;
@end
int printf(const char *, ...);
int fflush(void *);
#define say(...) (printf(__VA_ARGS__), fflush(0))

@interface Target : NSObject
- (id)nothing;
- (id)one:(id)a;
- (id)two:(id)a and:(id)b;
+ (id)named:(id)a;
@end
@implementation Target
- (id)nothing {
    say("nothing\n");
    return self;
}
- (id)one:(id)a {
    say("one %d\n", a != 0);
    return a;
}
- (id)two:(id)a and:(id)b {
    say("two %d %d\n", a != 0, b != 0);
    return b;
}
+ (id)named:(id)a {
    say("class %d\n", a != 0);
    return a;
}
@end

@interface NSApplication : NSObject
+ (instancetype)sharedApplication;
- (void)setServicesProvider:(id)provider;
- (id)servicesProvider;
@end
@interface Provider : NSObject
@end
@implementation Provider
- (void)dealloc {
    say("provider dealloc\n");
    [super dealloc];
}
@end

int main(void) {
    [[NSAutoreleasePool alloc] init];
    NSMenu *menu = [[NSMenu alloc] initWithTitle:@"m"];
    NSMenu *below = [[NSMenu alloc] initWithTitle:@"s"];
    NSMenuItem *a = [[NSMenuItem alloc] initWithTitle:@"a" action:0 keyEquivalent:@""];
    NSMenuItem *b = [[NSMenuItem alloc] initWithTitle:@"b" action:0 keyEquivalent:@""];
    NSMenuItem *c = [[NSMenuItem alloc] initWithTitle:@"c" action:0 keyEquivalent:@""];
    NSMenuItem *inner = [[NSMenuItem alloc] initWithTitle:@"i" action:0 keyEquivalent:@""];
    NSMenuItem *line = [NSMenuItem separatorItem];
    say("default %ld %ld\n", [a tag], [line tag]);
    [menu addItem:a];
    [menu addItem:line];
    [menu addItem:b];
    [menu addItem:c];
    [below addItem:inner];
    [c setSubmenu:below];
    say("zero %d %ld\n", [menu itemWithTag:0] == a, [menu indexOfItemWithTag:0]);
    [b setTag:5];
    [c setTag:5];
    say("set %ld\n", [b tag]);
    say("first %d %ld\n", [menu itemWithTag:5] == b, [menu indexOfItemWithTag:5]);
    [inner setTag:7];
    say("below %d %ld\n", [menu itemWithTag:7] == 0, [menu indexOfItemWithTag:7]);
    [a setTag:-3];
    [menu _setMenuName:@"NSAppleMenu"];
    say("named %d %ld\n", [menu title] != 0, [menu indexOfItemWithTag:5]);
    NSApplication *app = [NSApplication sharedApplication];
    Provider *provider = [[Provider alloc] init];
    [app setServicesProvider:provider];
    say("provider %d\n", [app servicesProvider] == provider);
    [provider release];
    say("provider released\n");
    Target *target = [[Target alloc] init];
    say("perform %d\n", [target performSelector:@selector(nothing)] == target);
    say("perform %d\n", [target performSelector:@selector(one:) withObject:target] == target);
    say("perform %d\n", [target performSelector:@selector(two:and:) withObject:0 withObject:target] == target);
    say("perform %d\n", [Target performSelector:@selector(named:) withObject:target] == target);
    say("negative %ld %d %ld\n", [a tag], [menu itemWithTag:-3] == a, [menu indexOfItemWithTag:99]);
    return 0;
}
