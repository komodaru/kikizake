// NSString: the constants clang lays out, the lengths and characters in UTF-16, the two case
// mappings over every code point, and their context. Declares what it uses; needs no SDK header.
typedef unsigned long NSUInteger;
typedef unsigned short unichar;
typedef signed char BOOL;
__attribute__((objc_root_class))
@interface NSObject {
    Class isa;
}
+ (instancetype)alloc;
- (BOOL)isEqual:(id)other;
@end
@interface NSString : NSObject
+ (instancetype)stringWithUTF8String:(const char *)bytes;
- (instancetype)initWithCharacters:(const unichar *)characters length:(NSUInteger)length;
- (NSUInteger)length;
- (unichar)characterAtIndex:(NSUInteger)index;
- (const char *)UTF8String;
- (NSString *)uppercaseString;
- (NSString *)lowercaseString;
- (NSString *)stringByAppendingString:(NSString *)other;
- (BOOL)isEqualToString:(NSString *)other;
@end

int printf(const char *, ...);

static void units(NSString *string) {
    for (NSUInteger i = 0; i < [string length]; i++) printf(" %04x", [string characterAtIndex:i]);
}

static void show(const char *name, NSString *string) {
    if (!string) {
        printf("%s nil\n", name);
        return;
    }
    const char *bytes = [string UTF8String];
    printf("%s %lu [%s]", name, [string length], bytes ? bytes : "(null)");
    units(string);
    printf("\n");
}

int main(void) {
    @autoreleasepool {
        NSString *ascii = @"Hello, World";
        show("ascii", ascii);
        show("upper", [ascii uppercaseString]);
        show("lower", [ascii lowercaseString]);
        show("empty", @"");
        show("wide", @"ß ﬁ İ ǅ ΟΔΟΣ Σ ｗ 😀 é é");
        show("wide-upper", [@"ß ﬁ İ ǅ ΟΔΟΣ Σ ｗ 😀 é é" uppercaseString]);
        show("wide-lower", [@"ß ﬁ İ ǅ ΟΔΟΣ Σ ｗ 😀 é é" lowercaseString]);
        show("sigma", [@"Σ ΣΑ ΑΣ ΑΣ. ΑΣΑ Α'Σ ΑΣ'Α" lowercaseString]);
        show("nul", @"a\0b");
        show("utf8", [NSString stringWithUTF8String:"caf\xc3\xa9"]);
        show("bad-utf8", [NSString stringWithUTF8String:"a\xff" "b"]);
        show("append", [ascii stringByAppendingString:@"!"]);
        printf("equal %d %d %d %d\n", [ascii isEqualToString:@"Hello, World"], [ascii isEqualToString:@"hello, world"],
               [@"\u00e9" isEqualToString:@"e\u0301"], [ascii isEqual:[[ascii stringByAppendingString:@""] lowercaseString]]);
        static const unichar lone[] = {0x61, 0xd800, 0x62};
        show("lone", [[NSString alloc] initWithCharacters:lone length:3]);
    }
    for (unsigned block = 0; block < 0x1100; block++) {
        @autoreleasepool {
            for (unsigned c = block * 256; c < block * 256 + 256; c++) {
                if (c >= 0xd800 && c < 0xe000) continue;
                unichar pair[2];
                NSUInteger length = 1;
                if (c < 0x10000) {
                    pair[0] = c;
                } else {
                    pair[0] = 0xd800 + ((c - 0x10000) >> 10);
                    pair[1] = 0xdc00 + ((c - 0x10000) & 0x3ff);
                    length = 2;
                }
                NSString *one = [[NSString alloc] initWithCharacters:pair length:length];
                NSString *upper = [one uppercaseString];
                NSString *lower = [one lowercaseString];
                if (![upper isEqualToString:one]) {
                    printf("U %x", c);
                    units(upper);
                    printf("\n");
                }
                if (![lower isEqualToString:one]) {
                    printf("L %x", c);
                    units(lower);
                    printf("\n");
                }
            }
        }
    }
    printf("done\n");
    return 0;
}
