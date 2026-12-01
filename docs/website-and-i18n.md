# Website and Multilingual Documentation

© Orbis Elite, Inc.

## Intent

Kelorin’s public documentation surface must be luxury, clear, and usable by
developers worldwide. The interactive preview lives in `site/` inside this
repository. Production `kelorinlabs.com` apps (www, Control Panel, developers)
live in the private KelorinLabs-Platform monorepo; structure is recorded in
[roadmap.md](roadmap.md).

## Current delivery

| Piece | Location |
| --- | --- |
| Luxury landing | `site/index.html` + `site/css/kelorin.css` |
| Locale engine | `site/js/i18n.js` |
| Catalogs | `site/i18n/{en,id,zh,ja,es,fr,de,pt,ko,ar,hi,ru}.json` |
| Normative contracts | English Markdown at repository root and `docs/` |

Open `site/index.html` locally (or serve `site/` statically). Choose a language
in the header, pass `?lang=id`, or accept browser locale detection.

## Language policy

- **English** is the reference edition for semantics, diagnostics, and APIs
- Localized UI and guides must identify their language and point to English contracts
- Translations must not silently change language behavior
- RTL is supported for Arabic (`dir=rtl` in the catalog)

## Expansion order

1. Deepen English topic pages linked from the landing surface
2. Add missing high-traffic locales using the English key set
3. Publish the same static site to the documentation host when the domain is ready
4. Keep brand tokens: Ember `#FF4D00`, Graphite `#0B0D10`, Light `#F7F8FA`

## Non-goals in this preview

- Telemetry or account walls
- Replacing normative Markdown contracts with marketing-only pages
- Claiming every world language is complete (catalogs cover major languages first)
