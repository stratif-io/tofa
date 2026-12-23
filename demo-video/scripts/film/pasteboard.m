// Gives the filmed process a pasteboard of its own, so that filming never touches the real one.
#import <AppKit/AppKit.h>
#import <objc/runtime.h>
@interface NSPasteboard (Film) @end
@implementation NSPasteboard (Film)
+ (NSPasteboard *)filmPasteboard { return [NSPasteboard pasteboardWithName:@"tofa-film"]; }
@end
__attribute__((constructor)) static void film(void) {
  method_exchangeImplementations(class_getClassMethod([NSPasteboard class], @selector(generalPasteboard)),
                                 class_getClassMethod([NSPasteboard class], @selector(filmPasteboard)));
}
