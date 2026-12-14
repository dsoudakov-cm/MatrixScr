#import <Cocoa/Cocoa.h>
#import <ScreenSaver/ScreenSaver.h>
#import "../rain.h"
#include <math.h>

static ScreenSaverDefaults *preferences(void) {
    return [ScreenSaverDefaults defaultsForModuleWithName:@"com.github.dsoudakov-cm.MatrixScr"];
}

@interface MatrixRainView : ScreenSaverView
- (void)applyPreset:(int)index;
@end

@implementation MatrixRainView {
    void *_player;
    uint32_t _options;
    NSMutableData *_pixels;
    NSWindow *_sheet;
    NSMutableArray<NSPopUpButton *> *_menus;
}
- (instancetype)initWithFrame:(NSRect)frame isPreview:(BOOL)preview {
    if ((self = [super initWithFrame:frame isPreview:preview])) {
        _player = rain_new();
        _pixels = [NSMutableData data];
        NSNumber *saved = [preferences() objectForKey:@"Options"];
        _options = saved ? saved.unsignedIntValue : rain_preset(0);
        self.animationTimeInterval = 1.0/30.0;
    }
    return self;
}
- (void)dealloc { rain_free(_player); }
- (void)animateOneFrame { [self setNeedsDisplay:YES]; }
- (void)drawRect:(NSRect)dirty {
    NSRect bounds = self.bounds;
    if (!_player || NSIsEmptyRect(bounds)) return;
    NSSize size = [self convertSizeToBacking:bounds.size];
    // Bound the software-rendering cost on Retina and 5K displays.
    double scale = fmin(1.0, sqrt(2073600.0 / fmax(1.0, size.width*size.height)));
    size_t w = fmax(1,round(size.width*scale)), h = fmax(1,round(size.height*scale));
    _pixels.length = w*h*4;
    rain_frame(_player,_pixels.mutableBytes,(uint32_t)w,(uint32_t)h,_options);
    CGColorSpaceRef colors = CGColorSpaceCreateDeviceRGB();
    CGContextRef bitmap = CGBitmapContextCreate(_pixels.mutableBytes,w,h,8,w*4,colors,
        kCGBitmapByteOrder32Little | kCGImageAlphaNoneSkipFirst);
    CGColorSpaceRelease(colors);
    if (!bitmap) return;
    CGImageRef image = CGBitmapContextCreateImage(bitmap);
    if (image) {
        CGContextRef ctx = NSGraphicsContext.currentContext.CGContext;
        CGContextSaveGState(ctx);
        if (self.isFlipped) {
            CGContextTranslateCTM(ctx,0,bounds.size.height);
            CGContextScaleCTM(ctx,1,-1);
        }
        CGContextDrawImage(ctx,NSRectToCGRect(bounds),image);
        CGContextRestoreGState(ctx);
        CGImageRelease(image);
    }
    CGContextRelease(bitmap);
}
- (void)applyPreset:(int)index { _options=rain_preset(index); }
- (BOOL)hasConfigureSheet { return YES; }
- (void)choosePreset:(NSButton *)button {
    uint32_t flags=rain_preset((uint32_t)button.tag);
    for (NSUInteger i=0;i<_menus.count;i++)
        [_menus[i] selectItemAtIndex:(flags>>(4*i))&15];
}
- (void)finishSheet:(NSButton *)button {
    if (button.tag) {
        _options=1u<<28;
        for (NSUInteger i=0;i<_menus.count;i++)
            _options |= (uint32_t)_menus[i].indexOfSelectedItem << (4*i);
        [preferences() setObject:@(_options) forKey:@"Options"];
        [preferences() synchronize];
    }
    [_sheet.sheetParent endSheet:_sheet];
}
- (NSWindow *)configureSheet {
    NSArray *labels=@[@"Density",@"Glyph size",@"Palette",@"Speed",@"Length",@"Camera",@"Effect"];
    NSArray *lists=@[
        @[@"Sparse",@"Light",@"Classic",@"Heavy",@"Downpour"],
        @[@"Tiny",@"Small",@"Medium",@"Large",@"Giant"],
        @[@"Matrix green",@"Ice blue",@"Crimson",@"Amber",@"Ultraviolet",@"Chroma"],
        @[@"0.25x",@"0.5x",@"1x",@"1.5x",@"2x",@"3x"],
        @[@"Sparks",@"Short",@"Classic",@"Long",@"Endless"],
        @[@"Still",@"Drift",@"Fly through",@"Slalom",@"Barrel roll",@"Warp drive"],
        @[@"Classic",@"Bullet time",@"Updraft",@"Shockwave",@"Glitch"]];
    _sheet=[[NSWindow alloc] initWithContentRect:NSMakeRect(0,0,430,340)
           styleMask:NSWindowStyleMaskTitled backing:NSBackingStoreBuffered defer:NO];
    _sheet.title=@"Matrix Rain Settings";
    _menus=[NSMutableArray array];
    for (NSUInteger i=0;i<labels.count;i++){
        CGFloat y=294-i*34;
        NSTextField *label=[NSTextField labelWithString:labels[i]];
        label.frame=NSMakeRect(32,y,110,22);
        [_sheet.contentView addSubview:label];
        NSPopUpButton *menu=[[NSPopUpButton alloc] initWithFrame:NSMakeRect(146,y,252,26) pullsDown:NO];
        [menu addItemsWithTitles:lists[i]];
        NSInteger choice=(_options>>(i*4))&15;
        [menu selectItemAtIndex:choice<menu.numberOfItems?choice:0];
        [_menus addObject:menu];
        [_sheet.contentView addSubview:menu];
    }
    NSArray *names=@[@"Reset",@"Red pill",@"Blue pill",@"Cancel",@"OK"];
    for (NSInteger i=0;i<5;i++){
        NSButton *b=[NSButton buttonWithTitle:names[i] target:self
                   action:(i<3?@selector(choosePreset:):@selector(finishSheet:))];
        b.tag=i<3?i:i-3;
        b.frame=NSMakeRect(9+82*i,22,84,32);
        if(i==4)b.keyEquivalent=@"\r";
        if(i==3)b.keyEquivalent=@"\033";
        [_sheet.contentView addSubview:b];
    }
    return _sheet;
}
@end

#ifdef PREVIEW_APP
int main(void) {
    @autoreleasepool {
        NSApplication *app=[NSApplication sharedApplication];
        [app setActivationPolicy:NSApplicationActivationPolicyRegular];
        NSWindow *win=[[NSWindow alloc] initWithContentRect:NSMakeRect(0,0,960,540)
            styleMask:NSWindowStyleMaskTitled|NSWindowStyleMaskResizable|NSWindowStyleMaskClosable
            backing:NSBackingStoreBuffered defer:NO];
        win.releasedWhenClosed=NO;
        win.title=@"Matrix Rain   •   1 / 2 / 3 presets     S settings     F fullscreen     Esc quit";
        MatrixRainView *view=[[MatrixRainView alloc] initWithFrame:win.contentView.bounds isPreview:YES];
        win.contentView=view;
        [win center];
        [win makeKeyAndOrderFront:nil];
        [app activateIgnoringOtherApps:YES];
        [NSEvent addLocalMonitorForEventsMatchingMask:NSEventMaskKeyDown handler:^NSEvent *(NSEvent *e){
            if(win.attachedSheet) return e;
            NSString *k=e.charactersIgnoringModifiers.lowercaseString;
            if(e.keyCode==53||[k isEqual:@"q"]) [app terminate:nil];
            else if([k isEqual:@"s"]) [win beginSheet:view.configureSheet completionHandler:nil];
            else if([k isEqual:@"f"]) [win toggleFullScreen:nil];
            else if([@[@"1",@"2",@"3"] containsObject:k]) [view applyPreset:k.intValue-1];
            else return e;
            return nil;
        }];
        [NSNotificationCenter.defaultCenter addObserverForName:NSWindowWillCloseNotification object:win
            queue:nil usingBlock:^(NSNotification *n){ [app terminate:nil]; }];
        [NSTimer scheduledTimerWithTimeInterval:1./30 repeats:YES block:^(NSTimer *t){[view animateOneFrame];}];
        [app run];
    }
    return 0;
}
#endif
