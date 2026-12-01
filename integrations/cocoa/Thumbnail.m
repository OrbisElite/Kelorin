/*
 * KELORIN | Desktop source thumbnails
 *
 * Purpose
 *   Portrait source excerpt with the original Kelorin symbol overhanging
 *   outside the lower-right page corner — no plate / rounded background.
 *
 * Maintenance
 *   Keep the page inset so the symbol can sit outside the paper.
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
    /* Original orange-transparent symbol only (no white-on-plate variant). */
    NSImage *badge = [bundle imageForResource:@"KelorinBadge"];
    CGFloat scale = MIN(request.maximumSize.width / 384.0, request.maximumSize.height / 512.0);
    QLThumbnailReply *reply = [QLThumbnailReply replyWithContextSize:NSMakeSize(384.0 * scale, 512.0 * scale) currentContextDrawingBlock:^BOOL {
        NSAffineTransform *transform = [NSAffineTransform transform]; [transform scaleBy:scale]; [transform concat];
        /* Page inset: leave a large transparent margin at right + bottom for exterior symbol. */
        NSRect page = NSMakeRect(20, 130, 220, 320);
        [[NSColor colorWithWhite:0.97 alpha:1] setFill];
        NSBezierPath *paper = [NSBezierPath bezierPathWithRoundedRect:page xRadius:6 yRadius:6];
        [paper fill];
        [[NSColor colorWithRed:1 green:0.30 blue:0 alpha:1] setFill];
        NSRectFill(NSMakeRect(NSMinX(page), NSMaxY(page) - 48, NSWidth(page), 8));
        [@"KELORIN" drawAtPoint:NSMakePoint(NSMinX(page) + 16, NSMaxY(page) - 42)
                 withAttributes:@{NSFontAttributeName:[NSFont boldSystemFontOfSize:24],
                                  NSForegroundColorAttributeName:NSColor.blackColor}];
        NSMutableParagraphStyle *paragraph = [NSMutableParagraphStyle new];
        paragraph.lineBreakMode = NSLineBreakByClipping;
        [source drawInRect:NSMakeRect(NSMinX(page) + 16, NSMinY(page) + 28, NSWidth(page) - 32, NSHeight(page) - 100)
            withAttributes:@{NSFontAttributeName:[NSFont monospacedSystemFontOfSize:11 weight:NSFontWeightRegular],
                             NSForegroundColorAttributeName:NSColor.darkGrayColor,
                             NSParagraphStyleAttributeName:paragraph}];

        if (badge) {
            /* Large original symbol: mostly outside the paper (bottom-right overhang). */
            CGFloat side = 168.0;
            NSRect mark = NSMakeRect(NSMaxX(page) + 2.0, NSMinY(page) - side + 36.0, side, side);
            [badge drawInRect:mark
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
