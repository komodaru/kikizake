// NSTimer on the main run loop of an application: when it fires, what it keeps, and how it ends.
// Declares what it uses; needs no SDK header.
typedef long NSInteger;
typedef signed char BOOL;
typedef double NSTimeInterval;
@class NSString;
__attribute__((objc_root_class))
@interface NSObject {
    Class isa;
}
+ (instancetype)alloc;
- (instancetype)init;
- (NSString *)description;
@end
@interface NSString : NSObject
- (const char *)UTF8String;
@end
@interface NSTimer : NSObject
+ (NSTimer *)timerWithTimeInterval:(NSTimeInterval)interval target:(id)target selector:(SEL)selector userInfo:(id)info repeats:(BOOL)repeats;
+ (NSTimer *)scheduledTimerWithTimeInterval:(NSTimeInterval)interval target:(id)target selector:(SEL)selector userInfo:(id)info repeats:(BOOL)repeats;
- (BOOL)isValid;
- (NSTimeInterval)timeInterval;
- (id)userInfo;
- (void)invalidate;
@end
@interface NSRunLoop : NSObject
+ (NSRunLoop *)mainRunLoop;
+ (NSRunLoop *)currentRunLoop;
- (void)addTimer:(NSTimer *)timer forMode:(NSString *)mode;
@end
extern NSString *const NSDefaultRunLoopMode;
extern NSString *const NSRunLoopCommonModes;
@interface NSApplication : NSObject
+ (NSApplication *)sharedApplication;
- (void)setDelegate:(id)delegate;
- (void)run;
- (void)terminate:(id)sender;
@end

int printf(const char *, ...);
int fflush(void *);
int usleep(unsigned int);
double CFAbsoluteTimeGetCurrent(void);

static double began;
/* the time since `began`, in tenths of a second */
static long tenths(void) {
    return (long)((CFAbsoluteTimeGetCurrent() - began) * 10 + 0.5);
}

static void kept(const char *name, NSTimer *timer) {
    printf("%s: valid %d interval %g\n", name, [timer isValid], [timer timeInterval]);
}

@interface Script : NSObject {
@public
    NSInteger slow;
    NSInteger quick;
    NSTimer *late;
}
@end
@implementation Script
- (void)once:(NSTimer *)timer {
    printf("once at %ld info %s\n", tenths(), [[[timer userInfo] description] UTF8String]);
    kept(" once inside", timer);
    fflush(0);
}
- (void)first:(NSTimer *)timer {
    printf("first\n");
}
- (void)second:(NSTimer *)timer {
    printf("second\n");
}
- (void)slow:(NSTimer *)timer {
    slow++;
    printf("slow %ld at %ld\n", slow, tenths());
    if (slow == 1) {
        usleep(2500000);
    }
    if (slow == 5) {
        [timer invalidate];
        kept(" slow inside", timer);
    }
    fflush(0);
}
- (void)tiny:(NSTimer *)timer {
    quick++;
    if (quick == 3) {
        [timer invalidate];
        printf("tiny fired %ld times\n", quick);
    }
}
- (void)late:(NSTimer *)timer {
    printf("end\n");
    kept("once after", late);
    fflush(0);
    [[NSApplication sharedApplication] terminate:0];
}
- (void)applicationDidFinishLaunching:(id)note {
    printf("did finish launching at %ld\n", tenths());
}
@end

int main(void) {
    NSApplication *application = [NSApplication sharedApplication];
    Script *script = [[Script alloc] init];
    [application setDelegate:script];
    began = CFAbsoluteTimeGetCurrent();
    NSTimer *idle = [NSTimer timerWithTimeInterval:0.1 target:script selector:@selector(first:) userInfo:0 repeats:1];
    kept("not added", idle);
    NSTimer *once = [NSTimer timerWithTimeInterval:0.3 target:script selector:@selector(once:) userInfo:@"mine" repeats:0];
    kept("once", once);
    [[NSRunLoop mainRunLoop] addTimer:once forMode:NSDefaultRunLoopMode];
    [[NSRunLoop mainRunLoop] addTimer:once forMode:NSDefaultRunLoopMode];
    script->late = once;
    NSTimer *a = [NSTimer timerWithTimeInterval:0.5 target:script selector:@selector(second:) userInfo:0 repeats:0];
    NSTimer *b = [NSTimer timerWithTimeInterval:0.5 target:script selector:@selector(first:) userInfo:0 repeats:0];
    [[NSRunLoop currentRunLoop] addTimer:b forMode:NSDefaultRunLoopMode];
    [[NSRunLoop currentRunLoop] addTimer:a forMode:NSRunLoopCommonModes];
    NSTimer *gone = [NSTimer scheduledTimerWithTimeInterval:0.4 target:script selector:@selector(first:) userInfo:0 repeats:1];
    [gone invalidate];
    kept("invalidated", gone);
    NSTimer *slow = [NSTimer scheduledTimerWithTimeInterval:1.0 target:script selector:@selector(slow:) userInfo:0 repeats:1];
    kept("scheduled", slow);
    [NSTimer scheduledTimerWithTimeInterval:0 target:script selector:@selector(tiny:) userInfo:0 repeats:1];
    [NSTimer scheduledTimerWithTimeInterval:6.5 target:script selector:@selector(late:) userInfo:0 repeats:0];
    printf("run\n");
    [application run];
    return 0;
}
