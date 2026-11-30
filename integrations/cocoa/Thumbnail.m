/*
 * KELORIN | Desktop source thumbnails
 *
 * Purpose
 *   Renders a portrait source excerpt with the KELORIN label and the approved
 *   exterior Kelorin logo badge at the lower-right edge of the page.
 *
 * Maintenance
 *   Keep the page inset so the badge can overhang without an opaque panel.
 *   Never compile or execute source text to produce a thumbnail.
 *
 * © Orbis Elite, Inc.
 */
#import <QuickLookThumbnailing/QuickLookThumbnailing.h>
#import "SourceView.h"

@interface KNThumbnail : QLThumbnailProvider
@end
@implementation KNThumbnail
- (void)provideThumbnailForFileRequest:(QLFileThumbnailRequest *)request completionHandler:(void (^)(QLThumbnailReply *, NSError *))handler {
    NSError *error = nil; NSData *data = KNReadSource(request.fileURL, &error);
    if (!data) { handler(nil, error ?: [NSError errorWithDomain:@"org.kelorin.source" code:2 userInfo:nil]); return; }
    NSString *source = [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding];
    if (!source) { handler(nil, [NSError errorWithDomain:@"org.kelorin.source" code:3 userInfo:nil]); return; }
    NSBundle *bundle = [NSBundle bundleForClass:[KNThumbnail class]];
    NSImage *badge = [bundle imageForResource:@"KelorinBadge"];
    CGFloat scale = MIN(request.maximumSize.width / 384.0, request.maximumSize.height / 512.0);
    QLThumbnailReply *reply = [QLThumbnailReply replyWithContextSize:NSMakeSize(384.0 * scale, 512.0 * scale) currentContextDrawingBlock:^BOOL {
        NSAffineTransform *transform = [NSAffineTransform transform]; [transform scaleBy:scale]; [transform concat];
        /* Transparent canvas; page is inset so the exterior badge can overhang. */
        NSRect page = NSMakeRect(24, 56, 300, 400);
        [[NSColor colorWithWhite:0.97 alpha:1] setFill];
        NSBezierPath *paper = [NSBezierPath bezierPathWithRoundedRect:page xRadius:6 yRadius:6];
        [paper fill];
        [[NSColor colorWithRed:1 green:0.30 blue:0 alpha:1] setFill];
        NSRectFill(NSMakeRect(NSMinX(page), NSMaxY(page) - 56, NSWidth(page), 8));
        [@"KELORIN" drawAtPoint:NSMakePoint(NSMinX(page) + 22, NSMaxY(page) - 48)
                 withAttributes:@{NSFontAttributeName:[NSFont boldSystemFontOfSize:28],
                                  NSForegroundColorAttributeName:NSColor.blackColor}];
        NSMutableParagraphStyle *paragraph = [NSMutableParagraphStyle new];
        paragraph.lineBreakMode = NSLineBreakByClipping;
        [source drawInRect:NSMakeRect(NSMinX(page) + 22, NSMinY(page) + 28, NSWidth(page) - 44, NSHeight(page) - 120)
            withAttributes:@{NSFontAttributeName:[NSFont monospacedSystemFontOfSize:11 weight:NSFontWeightRegular],
                             NSForegroundColorAttributeName:NSColor.darkGrayColor,
                             NSParagraphStyleAttributeName:paragraph}];
        if (badge) {
            NSSize badgeSize = NSMakeSize(96, 96);
            NSPoint origin = NSMakePoint(NSMaxX(page) - 36, NSMinY(page) - 28);
            [badge drawInRect:NSMakeRect(origin.x, origin.y, badgeSize.width, badgeSize.height)
                     fromRect:NSZeroRect
                    operation:NSCompositingOperationSourceOver
                     fraction:1.0
               respectFlipped:YES
                        hints:nil];
        }
        return YES;
    }];
    handler(reply, nil);
}
@end
