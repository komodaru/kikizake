// NSLevelIndicator: the style, range and value it is made with, what the setters keep in each style,
// and what accessibility reads and does with it. Declares what it uses; needs no SDK header.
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
- (NSString *)accessibilityRole;
- (NSString *)accessibilitySubrole;
- (id)accessibilityValue;
- (id)accessibilityMinValue;
- (id)accessibilityMaxValue;
- (BOOL)accessibilityPerformIncrement;
- (BOOL)accessibilityPerformDecrement;
- (void)setAccessibilityValue:(id)value;
@end
@interface NSString : NSObject
- (const char *)UTF8String;
@end
@interface NSNumber : NSObject
+ (NSNumber *)numberWithDouble:(double)value;
@end
@interface NSView : NSObject
- (instancetype)initWithFrame:(NSRect)frame;
@end
@interface NSControl : NSView
- (double)doubleValue;
- (void)setDoubleValue:(double)value;
- (int)intValue;
- (NSString *)stringValue;
- (void)setStringValue:(NSString *)value;
- (void)setTarget:(id)target;
- (void)setAction:(SEL)action;
- (void)setEnabled:(BOOL)flag;
- (BOOL)isContinuous;
- (id)cell;
@end
@interface NSLevelIndicator : NSControl
- (NSUInteger)levelIndicatorStyle;
- (void)setLevelIndicatorStyle:(NSUInteger)style;
- (double)minValue;
- (double)maxValue;
- (void)setMinValue:(double)value;
- (void)setMaxValue:(double)value;
- (double)warningValue;
- (double)criticalValue;
- (BOOL)isEditable;
- (BOOL)isEnabled;
- (NSInteger)numberOfTickMarks;
- (NSInteger)integerValue;
@end
@interface NSApplication : NSObject
+ (NSApplication *)sharedApplication;
@end

int printf(const char *, ...);

static const char *text(id value) {
    return value == 0 ? "nil" : [[value description] UTF8String];
}

static void show(const char *step, NSLevelIndicator *made) {
    printf("%s: style %lu value %.17g in %.17g %.17g int %d string [%s]\n", step, [made levelIndicatorStyle],
           [made doubleValue], [made minValue], [made maxValue], [made intValue], [[made stringValue] UTF8String]);
}

static void ax(const char *name, id element) {
    printf("%s: role %s subrole %s value %s min %s max %s\n", name, text([element accessibilityRole]),
           text([element accessibilitySubrole]), text([element accessibilityValue]),
           text([element accessibilityMinValue]), text([element accessibilityMaxValue]));
}

@interface Probe : NSObject
- (void)moved:(id)sender;
@end
@implementation Probe
- (void)moved:(id)sender {
    show(" in the action", sender);
}
@end

int main(void) {
    [NSApplication sharedApplication];
    Probe *probe = [[Probe alloc] init];
    static const double values[] = {2, 2.3, 2.5, 3.5, 4.7, -1, 9, 0};
    NSLevelIndicator *first = [[NSLevelIndicator alloc] initWithFrame:(NSRect){50, 230, 200, 20}];
    show("made", first);
    printf("warning %.17g critical %.17g editable %d enabled %d continuous %d ticks %ld\n", [first warningValue],
           [first criticalValue], [first isEditable], [first isEnabled], [first isContinuous],
           [first numberOfTickMarks]);
    for (NSUInteger style = 0; style < 4; style++) {
        NSLevelIndicator *made = [[NSLevelIndicator alloc] initWithFrame:(NSRect){50, 110, 200, 20}];
        [made setLevelIndicatorStyle:style];
        printf("style %lu\n", style);
        show(" made", made);
        printf(" editable %d\n", [made isEditable]);
        for (int at = 0; at < 8; at++) {
            printf("set %.17g\n", values[at]);
            [made setDoubleValue:values[at]];
            show(" after", made);
        }
        [made setDoubleValue:9];
        ax(" above", [made cell]);
        [made setDoubleValue:-1];
        ax(" below", [made cell]);
        [made setDoubleValue:3];
        ax(" indicator", made);
        ax(" cell", [made cell]);
        [made setDoubleValue:2.5];
        ax(" half", [made cell]);
        [made setMaxValue:2];
        show(" max 2", made);
        [made setMaxValue:10];
        show(" max 10", made);
        [made setMinValue:4];
        show(" min 4", made);
        [made setMinValue:20];
        show(" min 20", made);
        [made setMinValue:0];
        [made setMaxValue:5];
        [made setTarget:probe];
        [made setAction:@selector(moved:)];
        [made setDoubleValue:1];
        printf(" increment %d\n", [[made cell] accessibilityPerformIncrement]);
        show(" after", made);
        printf(" decrement %d\n", [[made cell] accessibilityPerformDecrement]);
        show(" after", made);
        printf(" ax set\n");
        [[made cell] setAccessibilityValue:[NSNumber numberWithDouble:4]];
        show(" after", made);
        [made setStringValue:@"3.25"];
        show(" string 3.25", made);
    }
    NSLevelIndicator *late = [[NSLevelIndicator alloc] initWithFrame:(NSRect){0, 0, 200, 20}];
    [late setDoubleValue:2.5];
    show("2.5 first", late);
    [late setLevelIndicatorStyle:3];
    show("then rating", late);
    [late setLevelIndicatorStyle:1];
    show("then continuous", late);
    [late setMaxValue:100];
    [late setDoubleValue:42.5];
    show("max 100, 42.5", late);
    [late setLevelIndicatorStyle:2];
    show("then discrete", late);
    return 0;
}
