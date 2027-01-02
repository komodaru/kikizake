// -[NSString intValue], integerValue, longLongValue and boolValue on texts at the edges: leading blanks and
// signs, trailing text, overflow, and characters that only look like digits. Declares what it uses; needs no SDK header.
typedef long NSInteger;
typedef signed char BOOL;

__attribute__((objc_root_class))
@interface NSObject {
    Class isa;
}
@end
@interface NSString : NSObject
+ (instancetype)stringWithUTF8String:(const char *)text;
- (int)intValue;
- (NSInteger)integerValue;
- (long long)longLongValue;
- (BOOL)boolValue;
@end
@interface NSAutoreleasePool : NSObject
+ (instancetype)alloc;
- (instancetype)init;
@end
int printf(const char *, ...);
int fflush(void *);
#define say(...) (printf(__VA_ARGS__), fflush(0))

int main(void) {
    [[NSAutoreleasePool alloc] init];
    const char *texts[] = {
        "", "0", "12", " 12abc", "-3.9", "+7", "\t\n 5", "\r\v\f6", "- 5", "--5", "+-5", "  ", "abc",
        "0x1A", "1e3", "2147483647", "2147483648", "-2147483648", "-2147483649", "99999999999",
        "-99999999999", "9223372036854775807", "9223372036854775808", "-9223372036854775809",
        "99999999999999999999999", "-0001", "Yes", "NO", "true", " +t", "-y", "00001", " 00Y", "+0 1", "t",
        "\xc2\xa0\x38", "\xe3\x80\x80\x39", "\xef\xbc\x91\xef\xbc\x92", "\xd9\xa3", "\xe2\x88\x92\x34", "1,000",
        // (which blanks are skipped, before and after a sign and before a letter, and which digits count)
        "\t5", " \t 5", "\n5", "\xe2\x80\x89\x35", "\xe2\x80\x8b\x35", "\xe1\x9a\x80\x35", "\xe2\x80\xaf\x35",
        "-\t5", "-\xc2\xa0\x35", "-\n5", "+ 5", "-  5", " t", "\tt", "\nt", "\xe3\x80\x80t", "\xc2\xa0Y",
        "1\xef\xbc\x92", "\xef\xbc\x92\x31", "\xe0\xa5\xa7\xe0\xa5\xa8", "\xf0\x9d\x9f\x99", "\xe2\x91\xa0",
        "\xef\xbc\x90\x31", "0\xef\xbc\x91", "\xef\xbc\x8d\x35", "\xef\xbc\x8b\x35", "-\xef\xbc\x95",
    };
    for (unsigned long i = 0; i < sizeof texts / sizeof *texts; i++) {
        NSString *text = [NSString stringWithUTF8String:texts[i]];
        say("%lu %d %ld %lld %d\n", i, [text intValue], [text integerValue], [text longLongValue], [text boolValue]);
    }
    return 0;
}
