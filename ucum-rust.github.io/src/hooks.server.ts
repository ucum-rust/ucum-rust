import type { Handle } from '@sveltejs/kit/hooks';
import { DEFAULT_LOCALE, bcp47, isLocale, isRtl } from '#lib/locales.js';

// Prerendered pages get the right <html lang> and dir from their URL, so the
// static HTML is correct before any script runs.
export const handle: Handle = ({ event, resolve }) => {
	const segment = event.url.pathname.split('/')[1];
	const locale = isLocale(segment) ? segment : DEFAULT_LOCALE;
	return resolve(event, {
		transformPageChunk: ({ html }) =>
			html.replace('%lang%', bcp47(locale)).replace('%dir%', isRtl(locale) ? 'rtl' : 'ltr')
	});
};
