# Locales

Status of the translated content and the localized website, following
[`spec/locales-for-global-sharing-with-svelte/`](../locales-for-global-sharing-with-svelte/index.md).

## Locales

| Code | Name | Content | Site |
|---|---|---|---|
| `en-us` | English - United States | `locales/en-us/` (source; American spelling) | <https://ucum-rust.github.io/en-us/> |
| `en-001` | English | `locales/en-001/` (British spelling) | <https://ucum-rust.github.io/en-001/> |
| `en-gb` | English - Great Britain | `locales/en-gb/` (British spelling) | <https://ucum-rust.github.io/en-gb/> |
| `zh-cn` | 中文 - 中国大陆 | `locales/zh-cn/` | <https://ucum-rust.github.io/zh-cn/> |
| `zh-001` | 中文 | `locales/zh-001/` (copy of `zh-cn`) | <https://ucum-rust.github.io/zh-001/> |
| `zh-tw` | 中文 - 台灣 | `locales/zh-tw/` (Traditional characters, adjusted from `zh-cn`) | <https://ucum-rust.github.io/zh-tw/> |
| `hi-in` | हिन्दी - भारत | `locales/hi-in/` | <https://ucum-rust.github.io/hi-in/> |
| `hi-001` | हिन्दी | `locales/hi-001/` (copy of `hi-in`) | <https://ucum-rust.github.io/hi-001/> |
| `hi-np` | हिन्दी - नेपाल | `locales/hi-np/` (copy of `hi-in`) | <https://ucum-rust.github.io/hi-np/> |
| `cy-gb` | Cymraeg - Prydain Fawr | `locales/cy-gb/` | <https://ucum-rust.github.io/cy-gb/> |
| `cy-001` | Cymraeg | `locales/cy-001/` (copy of `cy-gb`) | <https://ucum-rust.github.io/cy-001/> |
| `cy-ar` | Cymraeg - Ariannin | `locales/cy-ar/` (copy of `cy-gb`) | <https://ucum-rust.github.io/cy-ar/> |
| `ar-eg` | العربية - مصر | `locales/ar-eg/` | <https://ucum-rust.github.io/ar-eg/> |
| `ar-001` | العربية | `locales/ar-001/` (copy of `ar-eg`) | <https://ucum-rust.github.io/ar-001/> |
| `ar-dz` | العربية - الجزائر | `locales/ar-dz/` (copy of `ar-eg`) | <https://ucum-rust.github.io/ar-dz/> |
| `es-mx` | Español - México | `locales/es-mx/` (source) | <https://ucum-rust.github.io/es-mx/> |
| `es-001` | Español | `locales/es-001/` (copy of `es-mx`) | <https://ucum-rust.github.io/es-001/> |
| `es-es` | Español - España | `locales/es-es/` (adjusted from `es-mx`) | <https://ucum-rust.github.io/es-es/> |
| `fr-fr` | Français - France | `locales/fr-fr/` (source) | <https://ucum-rust.github.io/fr-fr/> |
| `fr-001` | Français | `locales/fr-001/` (copy of `fr-fr`) | <https://ucum-rust.github.io/fr-001/> |
| `fr-ca` | Français - Canada | `locales/fr-ca/` (adjusted from `fr-fr`) | <https://ucum-rust.github.io/fr-ca/> |
| `ru-ru` | Русский - Россия | `locales/ru-ru/` (source) | <https://ucum-rust.github.io/ru-ru/> |
| `ru-001` | Русский | `locales/ru-001/` (copy of `ru-ru`) | <https://ucum-rust.github.io/ru-001/> |
| `ru-by` | Русский - Беларусь | `locales/ru-by/` (adjusted from `ru-ru`) | <https://ucum-rust.github.io/ru-by/> |

## Content

Each `locales/<code>/` holds:

- `index.md`: the translated project README. Its H1 is the site's hero
  headline, its first paragraph the sub-headline, and its second paragraph
  the hero introduction.
- `README.md`: a symlink to `index.md`.
- `.locale-peer-id`: 32 lowercase hex digits and a newline, byte-identical
  across every locale's `index.md`, so "this page in locale X" resolves.
- `sitemap.xml`: the locale's pages on the site.

There are no topic subdirectories, so there are no per-locale slugs.

The website build (`ucum-rust.github.io/scripts/gen-units.js`) checks
the symlink, the peer id, and the H1-plus-two-paragraphs shape, and fails
on any mismatch. `src/lib/content.ts` fails the build when the site's
locale list (`src/lib/locales.ts`) and the content directories disagree.

## What is not translated

- **UCUM table data**: unit names, properties, print symbols, and the
  license notice. The UCUM License forbids modified versions of the table,
  and the notice is a legal text, so both appear as published, in English,
  marked `lang="en"`.
- **Crate output**: display names, error messages, and conversion failures
  are what the `ucum` binary prints, in English.
- **Code**: unit expressions, Rust, and shell commands. On right-to-left
  pages they keep left-to-right direction.
- **Proper nouns**: "UCUM License, Version 1.1", "The UCUM Organization",
  "Regenstrief Institute, Inc.", "MIT License", "Apache License, Version
  2.0", "Eclipse Public License 1.0" (en-gb keeps "License" in these).

## Website

- Routes: `/` and `/units/` are `en-us` without a prefix; every locale has
  `/<code>/` and `/<code>/units/`.
- UI strings: `src/lib/i18n.ts`, per language, falling back to English per
  key; `en-gb` and `en-001` override the British spellings.
- `<html lang dir>`: set at prerender by `src/hooks.server.ts`; Arabic is
  `rtl`.
- Language picker: `@lilydesignsystem/svelte-locale-picker`, labelled with
  endonyms, keeps the current page when switching.
- Hero "Translations:" line: the `-001` locales' endonyms.
- Sitemaps: `/sitemap.xml` (with `hreflang` alternates) and
  `/<code>/sitemap.xml`, written after the build by
  `scripts/build-sitemap.js`.

## Verified (2026-12-09)

- Every locale directory has `index.md`, the `README.md` symlink,
  `.locale-peer-id`, and `sitemap.xml`; internal links point to
  `../../` paths that exist.
- `en-us` has American spelling; `en-gb` and `en-001` have British
  spelling outside proper nouns.
- Every locale page renders its translated hero headline, sub-headline,
  introduction, and "Translations:" line; the picker changes colour on
  hover and opens below its button without shifting the page.
