// NSProgressIndicator as a spinning indicator: what setStyle: keeps and changes, and what
// accessibility reads of it. Declares what it uses; needs no SDK header.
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
- (id)accessibilityMinValue;
- (id)accessibilityMaxValue;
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
- (NSRect)frame;
@end
@interface NSProgressIndicator : NSView
- (NSUInteger)style;
- (void)setStyle:(NSUInteger)style;
- (BOOL)isIndeterminate;
- (void)setIndeterminate:(BOOL)flag;
- (double)doubleValue;
- (void)setDoubleValue:(double)value;
- (double)minValue;
- (double)maxValue;
- (BOOL)isDisplayedWhenStopped;
- (void)startAnimation:(id)sender;
- (void)stopAnimation:(id)sender;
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

static void show(const char *step, NSProgressIndicator *made) {
    NSRect at = [made frame];
    say("%s: style %lu indeterminate %d value %.17g in %.17g %.17g stopped-shown %d size %g %g\n", step, [made style], [made isIndeterminate],
        [made doubleValue], [made minValue], [made maxValue], [made isDisplayedWhenStopped], at.width, at.height);
    say("  role %s subrole %s description %s value %s min %s max %s label [%s]\n", text([made accessibilityRole]),
        text([made accessibilitySubrole]), text([made accessibilityRoleDescription]), text([made accessibilityValue]),
        text([made accessibilityMinValue]), text([made accessibilityMaxValue]), text([made accessibilityLabel]));
}

int main(void) {
    [NSApplication sharedApplication];
    NSProgressIndicator *made = [[NSProgressIndicator alloc] initWithFrame:(NSRect){20, 250, 32, 32}];
    show("made", made);
    [made setStyle:1];
    show("spinning", made);
    [made startAnimation:made];
    show("started", made);
    [made setDoubleValue:30];
    show("value 30", made);
    [made setIndeterminate:0];
    show("determinate", made);
    [made setDoubleValue:40];
    show("value 40", made);
    [made setIndeterminate:1];
    [made stopAnimation:made];
    show("stopped", made);
    [made setStyle:0];
    show("bar again", made);
    return 0;
}
