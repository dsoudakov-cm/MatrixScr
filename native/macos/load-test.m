#import <ScreenSaver/ScreenSaver.h>
int main(void) {
    @autoreleasepool {
        NSString *path=[NSFileManager.defaultManager.currentDirectoryPath stringByAppendingPathComponent:@"dist/Matrix.saver"];
        NSBundle *bundle=[NSBundle bundleWithPath:path];
        NSError *error=nil;
        if (![bundle loadAndReturnError:&error]) {NSLog(@"%@",error);return 1;}
        Class cls=bundle.principalClass;
        if (!cls || ![cls isSubclassOfClass:[ScreenSaverView class]]) return 2;
        NSLog(@"Loaded %@",NSStringFromClass(cls));
    }
    return 0;
}
