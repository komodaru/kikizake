// +[NSThread detachNewThreadSelector:toTarget:withObject:] with NSConditionLock handing turns between the two
// threads: what runs where, that each thread has its own autorelease pools, and that the target and the argument
// live while the thread runs. Declares what it uses; needs no SDK header.
typedef unsigned long NSUInteger;
typedef long NSInteger;
typedef signed char BOOL;

__attribute__((objc_root_class))
@interface NSObject {
    Class isa;
}
+ (instancetype)alloc;
- (instancetype)init;
- (instancetype)autorelease;
- (void)release;
- (void)dealloc;
@end
@interface NSAutoreleasePool : NSObject
- (void)drain;
@end
@interface NSConditionLock : NSObject
- (instancetype)initWithCondition:(NSInteger)condition;
- (void)lockWhenCondition:(NSInteger)condition;
- (void)unlockWithCondition:(NSInteger)condition;
- (void)unlock;
- (NSInteger)condition;
@end
@interface NSThread : NSObject
+ (void)detachNewThreadSelector:(SEL)selector toTarget:(id)target withObject:(id)argument;
@end
void *pthread_self(void);
int printf(const char *, ...);
int fflush(void *);
#define say(...) (printf(__VA_ARGS__), fflush(0))

static NSConditionLock *turn;
static void *first;

@interface Named : NSObject {
    const char *name;
}
+ (instancetype)named:(const char *)name;
@end
@implementation Named
+ (instancetype)named:(const char *)text {
    Named *made = [[Named alloc] init];
    made->name = text;
    return [made autorelease];
}
- (void)dealloc {
    // (the target and the argument end on the other thread, at no fixed moment)
    if (name) {
        say("dealloc %s\n", name);
    }
    [super dealloc];
}
@end

static void wait_for(NSInteger condition) {
    [turn lockWhenCondition:condition];
}

@interface Worker : Named
- (void)run:(Named *)argument;
@end
@implementation Worker
- (void)run:(Named *)argument {
    wait_for(1);
    say("run other %d\n", pthread_self() != first);
    NSAutoreleasePool *pool = [[NSAutoreleasePool alloc] init];
    [Named named:"theirs"];
    [turn unlockWithCondition:2];
    wait_for(3);
    say("draining theirs\n");
    [pool drain];
    [turn unlockWithCondition:4];
}
@end

int main(void) {
    NSAutoreleasePool *outer = [[NSAutoreleasePool alloc] init];
    first = pthread_self();
    turn = [[NSConditionLock alloc] initWithCondition:0];
    NSAutoreleasePool *inner = [[NSAutoreleasePool alloc] init];
    Worker *worker = (Worker *)[[Worker alloc] init];
    Named *argument = [[Named alloc] init];
    wait_for(0);
    [NSThread detachNewThreadSelector:@selector(run:) toTarget:worker withObject:argument];
    // The thread keeps both alive.
    [worker release];
    [argument release];
    say("released\n");
    [turn unlockWithCondition:1];
    wait_for(2);
    [Named named:"mine"];
    say("draining mine\n");
    [inner drain];
    say("condition %ld\n", [turn condition]);
    [turn unlockWithCondition:3];
    wait_for(4);
    say("done\n");
    [turn unlock];
    [outer drain];
    return 0;
}
