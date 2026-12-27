// NSSwitch: the state setState: keeps and clicking gives, and what accessibility calls it and the
// buttons of each type. Declares what it uses; needs no SDK header.
typedef struct {
    double x, y, width, height;
} NSRect;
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
@interface NSView : NSObject
- (instancetype)initWithFrame:(NSRect)frame;
@end
@interface NSControl : NSView
- (NSString *)stringValue;
- (void)setTarget:(id)target;
- (void)setAction:(SEL)action;
- (void)performClick:(id)sender;
- (NSString *)accessibilityRole;
- (NSString *)accessibilitySubrole;
- (id)accessibilityValue;
- (id)cell;
@end
@interface NSSwitch : NSControl
- (NSInteger)state;
- (void)setState:(NSInteger)state;
@end
@interface NSButton : NSControl
- (NSInteger)state;
- (void)setState:(NSInteger)state;
- (void)setAllowsMixedState:(BOOL)flag;
- (void)setButtonType:(NSUInteger)type;
@end
@interface NSObject (Described)
- (NSString *)description;
- (NSString *)accessibilityRole;
- (NSString *)accessibilitySubrole;
- (id)accessibilityValue;
@end
@interface NSApplication : NSObject
+ (NSApplication *)sharedApplication;
@end

int printf(const char *, ...);

static const char *text(id value) {
    return value == 0 ? "nil" : [[value description] UTF8String];
}

static void show(const char *step, NSSwitch *made) {
    printf("%s: state %ld value [%s]\n", step, [made state], [[made stringValue] UTF8String]);
}

static void ax(const char *name, id element) {
    printf("%s: role %s subrole %s value %s\n", name, text([element accessibilityRole]), text([element accessibilitySubrole]), text([element accessibilityValue]));
}

@interface Probe : NSObject
- (void)clicked:(id)sender;
@end
@implementation Probe
- (void)clicked:(id)sender {
    show(" in the action", sender);
}
@end

int main(void) {
    [NSApplication sharedApplication];
    Probe *probe = [[Probe alloc] init];
    NSSwitch *made = [[NSSwitch alloc] initWithFrame:(NSRect){50, 50, 38, 25}];
    show("made", made);
    [made setTarget:probe];
    [made setAction:@selector(clicked:)];
    static const NSInteger values[] = {1, 0, -1, 2, -2, 0};
    for (int at = 0; at < 6; at++) {
        printf("set %ld\n", values[at]);
        [made setState:values[at]];
        show(" after", made);
    }
    for (int at = 0; at < 3; at++) {
        [made performClick:0];
        show("clicked", made);
    }
    ax("switch", made);
    ax("switch cell", [made cell]);
    static const NSUInteger types[] = {0, 1, 2, 3, 4, 5, 6, 7};
    for (int at = 0; at < 8; at++) {
        NSButton *button = [[NSButton alloc] initWithFrame:(NSRect){0, 0, 100, 25}];
        [button setButtonType:types[at]];
        printf("type %lu\n", types[at]);
        for (int state = 0; state < 2; state++) {
            [button setState:state];
            ax(" button", button);
            ax(" cell", [button cell]);
        }
        [button setAllowsMixedState:1];
        [button setState:-1];
        ax(" mixed cell", [button cell]);
    }
    return 0;
}
