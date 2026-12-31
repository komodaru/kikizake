// An application in a bundle started by NSApplicationMain: what Info.plist's NSMainNibFile makes and in
// what order the delegate hears of it, up to terminate:. Declares what it uses.
typedef long NSInteger;
typedef unsigned long NSUInteger;
typedef signed char BOOL;
__attribute__((objc_root_class))
@interface NSObject {
    Class isa;
}
+ (instancetype)alloc;
- (instancetype)init;
@end
@interface NSString : NSObject
- (const char *)UTF8String;
@end
@interface NSArray : NSObject
- (NSUInteger)count;
@end
@interface NSApplication : NSObject
+ (NSApplication *)sharedApplication;
- (id)delegate;
- (id)mainMenu;
- (NSArray *)windows;
- (BOOL)isRunning;
- (NSInteger)activationPolicy;
- (void)terminate:(id)sender;
@end
@interface NSMenu : NSObject
- (NSString *)title;
@end
@interface NSWindow : NSObject
- (NSString *)title;
- (BOOL)isVisible;
- (BOOL)isKeyWindow;
- (BOOL)isMainWindow;
@end
@interface NSNotification : NSObject
- (NSString *)name;
- (id)object;
@end
extern NSApplication *NSApp;

int printf(const char *, ...);
int NSApplicationMain(int argc, const char **argv);
const char *object_getClassName(id);

@interface AppDelegate : NSObject {
    NSWindow *window;
}
@end

@implementation AppDelegate
- (instancetype)init {
    self = [super init];
    printf("init NSApp=%d\n", NSApp != 0);
    return self;
}
- (void)setWindow:(NSWindow *)value {
    printf("setWindow: %s delegate=%d\n", object_getClassName(value), [NSApp delegate] == self);
    window = value;
}
- (void)heard:(const char *)what {
    printf("%s delegate=%d window=%d visible=%d key=%d main=%d menu=%d windows=%lu running=%d\n", what,
        [NSApp delegate] == self, window != 0, [window isVisible], [window isKeyWindow], [window isMainWindow],
        [NSApp mainMenu] != 0, [[NSApp windows] count], [NSApp isRunning]);
}
- (void)awakeFromNib {
    [self heard:"awakeFromNib"];
}
- (void)applicationWillFinishLaunching:(NSNotification *)note {
    printf("%s object=%d\n", [[note name] UTF8String], [note object] == NSApp);
    [self heard:"willFinish"];
}
- (void)applicationDidFinishLaunching:(NSNotification *)note {
    printf("%s object=%d\n", [[note name] UTF8String], [note object] == NSApp);
    [self heard:"didFinish"];
    printf("policy %ld title \"%s\" menu \"%s\"\n", [NSApp activationPolicy], [[window title] UTF8String],
        [[[NSApp mainMenu] title] UTF8String]);
    [NSApp terminate:self];
    printf("after terminate:\n");
}
- (void)applicationWillTerminate:(NSNotification *)note {
    printf("%s object=%d\n", [[note name] UTF8String], [note object] == NSApp);
}
@end

int main(int argc, const char **argv) {
    printf("main NSApp=%d\n", NSApp != 0);
    return NSApplicationMain(argc, argv);
}
