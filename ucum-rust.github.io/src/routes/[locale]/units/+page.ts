import type { PageLoad } from './$types';
import { ui } from '#lib/i18n.js';
import { LOCALES } from '#lib/locales.js';

// One prerendered unit browser per locale.
export const entries = () => LOCALES.map((locale) => ({ locale }));

export const load: PageLoad = async ({ parent }) => {
	const { locale } = await parent();
	return { title: ui(locale).unitsTitle };
};
