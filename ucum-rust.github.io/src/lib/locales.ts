// The site's locales. Content for each lives in the crate repo at
// `locales/<code>/index.md` (spec/locale/index.md); scripts/gen-units.js
// reads the hero text from there into src/lib/generated/locales.json.

/** Every locale the site publishes, sorted by code (the picker's order). */
export const LOCALES = [
	'ar-001',
	'ar-dz',
	'ar-eg',
	'bn-001',
	'bn-bd',
	'bn-in',
	'cy-001',
	'cy-ar',
	'cy-gb',
	'da-001',
	'de-001',
	'de-at',
	'de-de',
	'en-001',
	'en-gb',
	'en-us',
	'es-001',
	'es-es',
	'es-mx',
	'fr-001',
	'fr-ca',
	'fr-fr',
	'hi-001',
	'hi-in',
	'hi-np',
	'id-001',
	'id-id',
	'id-my',
	'it-001',
	'it-it',
	'ja-001',
	'ja-jp',
	'ko-001',
	'ko-kr',
	'nl-001',
	'nl-nl',
	'pt-001',
	'pt-br',
	'pt-pt',
	'ru-001',
	'ru-by',
	'ru-ru',
	'sv-001',
	'sv-se',
	'sw-001',
	'sw-tz',
	'ur-001',
	'vi-001',
	'vi-vn',
	'zh-001',
	'zh-cn',
	'zh-tw'
] as const;

export type Locale = (typeof LOCALES)[number];

/** The root pages (`/`, `/units/`) are this locale, without a prefix. */
export const DEFAULT_LOCALE: Locale = 'en-us';

/** Each locale's name, in its own language. */
export const LOCALE_LABELS: Record<Locale, string> = {
	'ar-001': 'العربية',
	'ar-dz': 'العربية - الجزائر',
	'ar-eg': 'العربية - مصر',
	'bn-001': 'বাংলা',
	'bn-bd': 'বাংলা - বাংলাদেশ',
	'bn-in': 'বাংলা - ভারত',
	'cy-001': 'Cymraeg',
	'cy-ar': 'Cymraeg - Ariannin',
	'cy-gb': 'Cymraeg - Prydain Fawr',
	'da-001': 'Dansk',
	'de-001': 'Deutsch',
	'de-at': 'Deutsch - Österreich',
	'de-de': 'Deutsch - Deutschland',
	'en-001': 'English',
	'en-gb': 'English - Great Britain',
	'en-us': 'English - United States',
	'es-001': 'Español',
	'es-es': 'Español - España',
	'es-mx': 'Español - México',
	'fr-001': 'Français',
	'fr-ca': 'Français - Canada',
	'fr-fr': 'Français - France',
	'hi-001': 'हिन्दी',
	'hi-in': 'हिन्दी - भारत',
	'hi-np': 'हिन्दी - नेपाल',
	'id-001': 'Bahasa Indonesia',
	'id-id': 'Bahasa Indonesia - Indonesia',
	'id-my': 'Bahasa Indonesia - Malaysia',
	'it-001': 'Italiano',
	'it-it': 'Italiano - Italia',
	'ja-001': '日本語',
	'ja-jp': '日本語 - 日本',
	'ko-001': '한국어',
	'ko-kr': '한국어 - 대한민국',
	'nl-001': 'Nederlands',
	'nl-nl': 'Nederlands - Nederland',
	'pt-001': 'Português',
	'pt-br': 'Português - Brasil',
	'pt-pt': 'Português - Portugal',
	'ru-001': 'Русский',
	'ru-by': 'Русский - Беларусь',
	'ru-ru': 'Русский - Россия',
	'sv-001': 'Svenska',
	'sv-se': 'Svenska - Sverige',
	'sw-001': 'Kiswahili',
	'sw-tz': 'Kiswahili - Tanzania',
	'ur-001': 'اردو',
	'vi-001': 'Tiếng Việt',
	'vi-vn': 'Tiếng Việt - Việt Nam',
	'zh-001': '中文',
	'zh-cn': '中文 - 中国大陆',
	'zh-tw': '中文 - 台灣'
};

export const isLocale = (code: string | undefined): code is Locale =>
	(LOCALES as readonly string[]).includes(code ?? '');

/** BCP 47 form for `lang` and `hreflang`: `en-001` → `en-001`, `zh-cn` → `zh-CN`. */
export const bcp47 = (code: string): string =>
	code.replace(/-([a-z]{2})$/, (_, region: string) => `-${region.toUpperCase()}`);

export const isRtl = (code: string): boolean => code.startsWith('ar-') || code.startsWith('ur-');

/** The `-001` (worldwide) locales, listed in the hero's "Translations" line. */
export const WORLD_LOCALES = LOCALES.filter((code) => code.endsWith('-001'));

/**
 * The path prefix for a locale: '' for the root (default) pages, or
 * `/<code>`. Route paths are written as `${prefix(locale)}/units/`.
 */
export const prefix = (locale: Locale, rooted: boolean): string => (rooted ? '' : `/${locale}`);
