// Each locale's hero text, generated from the crate repo's
// locales/<code>/index.md by scripts/gen-units.js.

import generated from './generated/locales.json';
import { LOCALES, type Locale } from './locales.js';

export type Hero = { code: string; headline: string; subheadline: string; introHtml: string };

const heroes = new Map((generated as Hero[]).map((hero) => [hero.code, hero]));

// The site's locale list and the content directories must agree.
const missing = LOCALES.filter((code) => !heroes.has(code));
const extra = [...heroes.keys()].filter((code) => !(LOCALES as readonly string[]).includes(code));
if (missing.length || extra.length) {
	throw new Error(
		`locales out of sync: missing content for [${missing.join(', ')}], no route for [${extra.join(', ')}]`
	);
}

export const hero = (locale: Locale): Hero => heroes.get(locale) as Hero;
