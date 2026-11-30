/*
 * KELORIN | Desktop application entry point
 *
 * Purpose
 *   Hosts the native Kelorin source viewer.
 *
 * Maintenance
 *   Viewer behavior is distinct from compiler execution.
 *
 * © Orbis Elite, Inc.
 */
#import "SourceView.h"

@interface KNApplication : NSObject <NSApplicationDelegate, NSWindowDelegate>
@property (nonatomic, strong) NSMutableArray<NSWindow *> *windows;
@end
@implementation KNApplication
- (instancetype)init { if ((self = [super init])) _windows = [NSMutableArray new]; return self; }
- (void)openDocument:(id)sender {
    (void)sender;
    NSOpenPanel *panel = [NSOpenPanel openPanel];
    panel.allowedFileTypes = @[@"kn"]; panel.allowsMultipleSelection = NO;
    if ([panel runModal] == NSModalResponseOK)
        [self application:NSApp openFile:panel.URL.path];
}
- (void)applicationWillFinishLaunching:(NSNotification *)note {
    (void)note;
    NSMenu *menu = [NSMenu new];
    NSMenuItem *applicationItem = [NSMenuItem new]; [menu addItem:applicationItem];
    NSMenu *applicationMenu = [[NSMenu alloc] initWithTitle:@"Kelorin"];
    [applicationMenu addItemWithTitle:@"Quit Kelorin" action:@selector(terminate:) keyEquivalent:@"q"];
    applicationItem.submenu = applicationMenu;
    NSMenuItem *fileItem = [NSMenuItem new]; [menu addItem:fileItem];
    NSMenu *fileMenu = [[NSMenu alloc] initWithTitle:@"File"];
    NSMenuItem *openItem = [fileMenu addItemWithTitle:@"Open Source…" action:@selector(openDocument:) keyEquivalent:@"o"];
    openItem.target = self;
    [fileMenu addItemWithTitle:@"Close" action:@selector(performClose:) keyEquivalent:@"w"];
    fileItem.submenu = fileMenu;
    NSMenuItem *editItem = [NSMenuItem new]; [menu addItem:editItem];
    NSMenu *editMenu = [[NSMenu alloc] initWithTitle:@"Edit"];
    [editMenu addItemWithTitle:@"Copy" action:@selector(copy:) keyEquivalent:@"c"];
    [editMenu addItemWithTitle:@"Select All" action:@selector(selectAll:) keyEquivalent:@"a"];
    editItem.submenu = editMenu; NSApp.mainMenu = menu;
}
- (BOOL)application:(NSApplication *)application openFile:(NSString *)path {
    (void)application;
    NSError *error = nil; NSData *data = KNReadSource([NSURL fileURLWithPath:path], &error);
    if (!data) { if (error) [NSApp presentError:error]; return NO; }
    NSWindow *window = [[NSWindow alloc] initWithContentRect:NSMakeRect(0, 0, 900, 650)
        styleMask:NSWindowStyleMaskTitled | NSWindowStyleMaskClosable | NSWindowStyleMaskResizable
        backing:NSBackingStoreBuffered defer:NO];
    window.title = [@"KELORIN — " stringByAppendingString:path.lastPathComponent];
    window.releasedWhenClosed = NO; window.delegate = self;
    window.contentView = KNSourceView(data, [NSBundle mainBundle]);
    [self.windows addObject:window]; [window center]; [window makeKeyAndOrderFront:nil]; return YES;
}
- (void)applicationDidFinishLaunching:(NSNotification *)note {
    (void)note;
    if (!self.windows.count) [self openDocument:nil];
}
- (void)windowWillClose:(NSNotification *)note {
    [self.windows removeObject:note.object];
}
- (BOOL)applicationShouldHandleReopen:(NSApplication *)application hasVisibleWindows:(BOOL)visible {
    (void)application;
    if (!visible) [self openDocument:nil];
    return YES;
}
@end

int main(void) {
    @autoreleasepool {
        NSApplication *app = [NSApplication sharedApplication];
        KNApplication *delegate = [KNApplication new]; app.delegate = delegate;
        [app setActivationPolicy:NSApplicationActivationPolicyRegular]; [app run];
    }
    return 0;
}
