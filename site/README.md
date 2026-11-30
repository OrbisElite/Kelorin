# Kelorin Documentation Site

© Orbis Elite, Inc.

Luxury, multilingual documentation surface for Kelorin. Open `index.html` after
extracting the repository (or serve the `site/` folder with any static host).

## Languages

English, Bahasa Indonesia, 中文, 日本語, Español, Français, Deutsch, Português,
한국어, العربية, हिन्दी, Русский.

Select a language in the page header, use `?lang=id`, or rely on browser locale
detection. Catalogs live in `i18n/*.json`. English remains the reference edition.

## Design

- Kelorin Ember `#FF4D00`, Graphite `#0B0D10`, Light `#F7F8FA`
- Centered brand hero with approved horizontal logo
- No third-party frameworks, fonts CDNs, or analytics
- Works offline from the repository tree

## Expand

1. Add a locale file under `i18n/` using the English key set.
2. Register the language code in `js/i18n.js` (`SUPPORTED`) and the `<select>`.
3. Deep topic pages can be added under `docs/<lang>/` while linking back to the
   normative English contracts in the repository root and `docs/`.

Normative language behavior remains in `LANGUAGE_SPECIFICATION.md` and related
English contracts. Localized pages explain; they do not silently change semantics.
