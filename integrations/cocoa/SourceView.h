/* © Orbis Elite, Inc. */
#import <Cocoa/Cocoa.h>
NSData *KNReadSource(NSURL *url, NSError **error);
NSView *KNSourceView(NSData *data, NSBundle *bundle);
