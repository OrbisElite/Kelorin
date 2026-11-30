/*
 * KELORIN | Read-only source presentation
 *
 * Purpose
 *   Loads bounded source data and constructs the native source view.
 *
 * Maintenance
 *   Previewing a source file must not modify or execute its contents.
 *
 * © Orbis Elite, Inc.
 */
#import "SourceView.h"

NSData *KNReadSource(NSURL *url, NSError **error) {
    if (!url.isFileURL) return nil;
    NSFileHandle *file = [NSFileHandle fileHandleForReadingFromURL:url error:error];
    if (!file) return nil;
    NSData *data = nil;
    @try { data = [file readDataOfLength:65537]; }
    @catch (NSException *exception) { (void)exception; }
    @finally { [file closeFile]; }
    if (!data || data.length > 65536) {
        if (error) *error = [NSError errorWithDomain:@"org.kelorin.source" code:1 userInfo:@{NSLocalizedDescriptionKey:@"Preview requires a readable source file of at most 64 KiB."}];
        return nil;
    }
    return data;
}

NSView *KNSourceView(NSData *data, NSBundle *bundle) {
    (void)bundle;
    NSView *root = [[NSView alloc] initWithFrame:NSMakeRect(0, 0, 900, 650)];
    root.autoresizingMask = NSViewWidthSizable | NSViewHeightSizable;
    NSTextField *title = [NSTextField labelWithString:@"KELORIN"];
    title.font = [NSFont boldSystemFontOfSize:26]; title.frame = NSMakeRect(24, 596, 700, 34);
    title.autoresizingMask = NSViewWidthSizable | NSViewMinYMargin; [root addSubview:title];
    NSTextField *subtitle = [NSTextField labelWithString:@"KELORIN source file · read-only preview"];
    subtitle.frame = NSMakeRect(24, 571, 700, 24);
    subtitle.autoresizingMask = NSViewWidthSizable | NSViewMinYMargin; [root addSubview:subtitle];
    NSScrollView *scroll = [[NSScrollView alloc] initWithFrame:NSMakeRect(20, 20, 860, 535)];
    scroll.hasVerticalScroller = YES; scroll.hasHorizontalScroller = YES;
    scroll.autoresizingMask = NSViewWidthSizable | NSViewHeightSizable;
    NSTextView *text = [[NSTextView alloc] initWithFrame:scroll.bounds];
    text.editable = NO; text.selectable = YES; text.richText = NO;
    text.automaticLinkDetectionEnabled = NO; text.font = [NSFont monospacedSystemFontOfSize:14 weight:NSFontWeightRegular];
    text.string = [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding] ?: @"This source is not valid UTF-8.";
    text.verticallyResizable = YES; text.horizontallyResizable = YES;
    text.textContainer.widthTracksTextView = NO;
    text.textContainer.containerSize = NSMakeSize(1000000, 1000000);
    scroll.documentView = text; [root addSubview:scroll];
    return root;
}
