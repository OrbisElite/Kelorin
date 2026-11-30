/*
 * KELORIN | Desktop preview extension
 *
 * Purpose
 *   Loads source into the native read-only preview view.
 *
 * Maintenance
 *   Report read failures through the completion handler.
 *
 * © Orbis Elite, Inc.
 */
#import <Quartz/Quartz.h>
#import "SourceView.h"

@interface KNPreview : NSViewController <QLPreviewingController>
@end
@implementation KNPreview
- (void)loadView {
    self.view = [[NSView alloc] initWithFrame:NSMakeRect(0, 0, 900, 650)];
    self.preferredContentSize = NSMakeSize(900, 650);
}
- (void)preparePreviewOfFileAtURL:(NSURL *)url completionHandler:(void (^)(NSError *))handler {
    NSError *error = nil;
    NSData *data = KNReadSource(url, &error);
    if (!data) {
        NSError *failure = error ?: [NSError errorWithDomain:@"org.kelorin.source" code:2
            userInfo:@{NSLocalizedDescriptionKey:@"The source file could not be read."}];
        NSLog(@"KELORIN preview read failed: domain=%@ code=%ld", failure.domain, (long)failure.code);
        handler(failure);
        return;
    }
    dispatch_async(dispatch_get_main_queue(), ^{
        NSError *failure = nil;
        @try {
            /* Keep the host-owned root view stable across preview requests. */
            NSView *container = self.view;
            NSView *content = KNSourceView(data, NSBundle.mainBundle);
            for (NSView *child in [container.subviews copy]) [child removeFromSuperview];
            content.frame = container.bounds;
            content.autoresizingMask = NSViewWidthSizable | NSViewHeightSizable;
            [container addSubview:content];
            self.preferredContentSize = NSMakeSize(900, 650);
        } @catch (NSException *exception) {
            NSLog(@"KELORIN preview rendering failed: %@", exception.name);
            failure = [NSError errorWithDomain:@"org.kelorin.source" code:4
                userInfo:@{NSLocalizedDescriptionKey:@"The source preview could not be displayed."}];
        }
        handler(failure);
    });
}
@end
