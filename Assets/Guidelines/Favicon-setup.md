# Favicon Setup

© Orbis Elite, Inc.

Copy `Favicons` into your own project's static asset directory. Adapt the paths
in `head.html` to the directory that your server actually exposes, then place
those elements in the document head. The manifest uses paths relative to its
own location. Review its name, start URL, scope, colors, and display behavior
for the application being built. The example is a template, not a published site.

Use the dedicated maskable exports when a host applies a shape mask. The essential
symbol fits inside the centered safe circle with radius 40% of the square width;
the outer charcoal background is intentionally available for cropping. Ordinary
transparent favicons and maskable icons serve different display purposes.

ICO contains 16, 24, 32, 48, 64, 128, and 256 pixel frames. The SVG favicon can
scale without embedded raster data. Touch images have an opaque background.
The monochrome SVG alternatives support hosts requiring a single-color silhouette.

Installation of a favicon does not register Kelorin as a language or associate
`.kn` files with a system application. Verify browser caching, host integration,
and contrast in the actual project after deployment.

Technical references:

- https://html.spec.whatwg.org/multipage/links.html#rel-icon
- https://www.w3.org/TR/appmanifest/#icon-masks
