import { error } from '@sveltejs/kit';
import type { LayoutLoad } from './$types';
import { isLocale } from '#lib/locales.js';
import { ui } from '#lib/i18n.js';

// This locale's own title overrides the root layout's English one in the
// merged page.data, so the header, <title>, and share title are translated.
export const load: LayoutLoad = ({ params }) => {
	if (!isLocale(params.locale)) error(404, `Unknown locale: ${params.locale}`);
	return { locale: params.locale, title: ui(params.locale).siteTitle };
};
