// The site's locales. Content for each lives in the crate repo at
// `locales/<code>/index.md` (spec/locale/index.md); scripts/gen-units.js
// reads the hero text from there into src/lib/generated/locales.json.

/** Every locale the site publishes, sorted by code (the picker's order). */
export const LOCALES = [
	'ar-001',
	'ar-eg',
	'cy-001',
	'cy-gb',
	'en-001',
	'en-gb',
	'en-us',
	'hi-001',
	'hi-in',
	'zh-001',
	'zh-cn'
] as const;

export type Locale = (typeof LOCALES)[number];

/** The root pages (`/`, `/units/`) are this locale, without a prefix. */
export const DEFAULT_LOCALE: Locale = 'en-us';

/** Each locale's name, in its own language. */
export const LOCALE_LABELS: Record<Locale, string> = {
	'ar-001': 'العربية',
	'ar-eg': 'العربية - مصر',
	'cy-001': 'Cymraeg',
	'cy-gb': 'Cymraeg - Prydain Fawr',
	'en-001': 'English',
	'en-gb': 'English - Great Britain',
	'en-us': 'English - United States',
	'hi-001': 'हिन्दी',
	'hi-in': 'हिन्दी - भारत',
	'zh-001': '中文',
	'zh-cn': '中文 - 中国大陆'
};

export const isLocale = (code: string | undefined): code is Locale =>
	(LOCALES as readonly string[]).includes(code ?? '');

/** BCP 47 form for `lang` and `hreflang`: `en-001` → `en-001`, `zh-cn` → `zh-CN`. */
export const bcp47 = (code: string): string =>
	code.replace(/-([a-z]{2})$/, (_, region: string) => `-${region.toUpperCase()}`);

export const isRtl = (code: string): boolean => code.startsWith('ar-');

/** The `-001` (worldwide) locales, listed in the hero's "Translations" line. */
export const WORLD_LOCALES = LOCALES.filter((code) => code.endsWith('-001'));

/**
 * The path prefix for a locale: '' for the root (default) pages, or
 * `/<code>`. Route paths are written as `${prefix(locale)}/units/`.
 */
export const prefix = (locale: Locale, rooted: boolean): string => (rooted ? '' : `/${locale}`);
